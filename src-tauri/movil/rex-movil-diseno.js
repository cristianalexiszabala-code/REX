/* REX móvil · diseño v1.0
 * Se carga DESPUÉS de app.js y telefono.js. No cambia nada de la lógica: solo el aspecto.
 *  - Fondos del PC como imagen ligera (carpeta fondos/), con movimiento suave opcional.
 *  - Fondo animado de verdad (rex-fondos.js, WebGL) solo si el usuario lo pide y el teléfono tiene RAM.
 *  - Botón de estilo en la barra de arriba: fondo, modo, movimiento y cristal.
 *  - Portadas con colores por juego, anillos en el monitor del PC y pasos en "Conectar".
 * Guarda en localStorage 'rex.movil.diseno'. Firmado: CAZU
 */
(function () {
  "use strict";
  const $ = s => document.querySelector(s), $$ = s => [...document.querySelectorAll(s)];
  const FONDOS = [["agujero", "Agujero"], ["quasar", "Quasar"], ["ojo", "Ojo"], ["neon", "Neón"], ["galaxia", "Galaxia"],
    ["aurora", "Aurora"], ["oceano", "Océano"], ["retro", "Retro"], ["suave", "Suave"], ["pop", "Pop"]];
  const RAM = navigator.deviceMemory || 4;                  // GB aproximados (Chrome/WebView)
  const POCA_RAM = RAM <= 2;
  const DEF = { fondo: "agujero", modo: "imagen", movimiento: !POCA_RAM, cristal: false };
  let cfg = Object.assign({}, DEF);
  try { Object.assign(cfg, JSON.parse(localStorage.getItem("rex.movil.diseno") || "{}")); } catch (e) {}
  // Si en el PC se eligió fondo (lo manda el emparejamiento), se puede pasar con RexMovilDiseno.poner({fondo}).
  const guardar = () => { try { localStorage.setItem("rex.movil.diseno", JSON.stringify(cfg)); } catch (e) {} };
  const base = (document.currentScript && document.currentScript.src.replace(/[^/]*$/, "")) || "";

  /* ---------- fondo ---------- */
  const capa = document.createElement("div"); capa.id = "rxmFondo"; capa.setAttribute("aria-hidden", "true");
  document.body.prepend(capa);
  let img = null, vivo = null;
  function ponerImagen(id) {
    const n = document.createElement("div"); n.className = "img";
    const pre = new Image(); pre.decoding = "async";
    pre.onload = () => { n.style.backgroundImage = `url("${pre.src}")`; capa.prepend(n); requestAnimationFrame(() => n.classList.add("lista"));
      const viejo = img; img = n; if (viejo) setTimeout(() => viejo.remove(), 850); };
    pre.src = base + "fondos/" + id + ".jpg";
  }
  function cargarScript(src) { return new Promise((ok, mal) => { if (window.RexFondos) return ok(); const s = document.createElement("script"); s.src = src; s.onload = ok; s.onerror = mal; document.head.append(s); }); }
  async function ponerVivo(id) {
    try {
      await cargarScript(base + "rex-fondos.js");
      if (!vivo) { vivo = RexFondos.montar(capa, id, { calidad: "movil", fpsMax: 30, fpsSinFoco: 0 }); vivo.calidad("movil"); }
      else vivo.cambiar(id);
      if (img) { img.remove(); img = null; }
    } catch (e) { cfg.modo = "imagen"; aplicar(); }
  }
  function quitarVivo() { if (vivo) { try { vivo.destruir ? vivo.destruir() : vivo.pausar(); } catch (e) {} capa.querySelectorAll("canvas").forEach(c => c.remove()); vivo = null; } }

  function aplicar() {
    const b = document.body;
    b.dataset.fondo = cfg.fondo;
    b.classList.toggle("rxm-simple", cfg.modo === "simple");
    b.classList.toggle("rxm-mov", !!cfg.movimiento);
    b.classList.toggle("rxm-deriva", !!cfg.movimiento && RAM >= 6);   // mover el fondo entero redibuja la pantalla sin parar
    b.classList.toggle("rxm-cristal", !!cfg.cristal);
    if (cfg.modo === "vivo" && !POCA_RAM) ponerVivo(cfg.fondo);
    else { quitarVivo(); if (cfg.modo === "imagen") ponerImagen(cfg.fondo); }
    clearTimeout(tMedir); if (!cfg.manual) tMedir = setTimeout(medir, 3000);
    const tc = $('meta[name="theme-color"]'); if (tc) tc.content = "#07040c";
  }

  /* ---------- si va lento, REX quita efectos solo (uno por vez, del más pesado al más leve) ----------
   * No toca nada si el usuario ya eligió en la hoja de estilo (cfg.manual). */
  let tMedir = 0;
  function medir() {
    const dif = []; let antes = 0;
    const paso = t => {
      if (document.hidden || document.body.classList.contains("jugando")) { tMedir = setTimeout(medir, 5000); return; }
      if (antes) dif.push(t - antes); antes = t;
      if (dif.length < 40) return void requestAnimationFrame(paso);
      if (dif.sort((a, b) => a - b)[20] < 28) return;           // 36 FPS o más: se queda como está
      if (cfg.manual) return;
      if (cfg.modo === "vivo") cfg.modo = "imagen";
      else if (cfg.cristal) cfg.cristal = false;
      else if (cfg.movimiento) cfg.movimiento = false;
      else return;
      guardar(); aplicar(); window.REX?.aviso?.("REX iba lento: quité un efecto para que vaya más fluido");
    };
    requestAnimationFrame(paso);
  }

  // Al jugar o con la app en segundo plano, el fondo animado se para (RAM y batería para el juego).
  // Si REX no se ve (hay un juego encima), además se suelta entero: el WebGL y la imagen ocupan memoria de la gráfica.
  let soltado = false;
  const pausa = () => {
    if (document.hidden) { if (vivo || img) { quitarVivo(); img?.remove(); img = null; soltado = true; } return; }
    if (soltado) { soltado = false; return aplicar(); }
    if (vivo) document.body.classList.contains("jugando") ? vivo.pausar() : vivo.reanudar();
  };
  document.addEventListener("visibilitychange", pausa);
  new MutationObserver(pausa).observe(document.body, { attributes: true, attributeFilter: ["class"] });

  /* ---------- colores por juego (como las portadas generadas del PC) ---------- */
  function colores(nombre) {
    let h = 0; for (const c of String(nombre)) h = (h * 31 + c.charCodeAt(0)) >>> 0;
    const a = h % 360, b = (a + 40 + (h >> 9) % 80) % 360;
    return [`hsl(${a} 70% 55%)`, `hsl(${b} 80% 50%)`];
  }
  function pintarJuegos(raiz) {
    (raiz || document).querySelectorAll(".juego, .local").forEach(el => {
      if (el.dataset.rxm) return; el.dataset.rxm = "1";
      const n = el.querySelector("b")?.textContent || el.dataset.id || "";
      const [a, b] = colores(n); el.style.setProperty("--j1", a); el.style.setProperty("--j2", b);
    });
  }
  /* ---------- anillos del monitor ---------- */
  function pintarMonitor() {
    ["#mCpu", "#mRam", "#mGpu", "#mTemp"].forEach(s => { const b = $(s); if (!b) return; const v = parseFloat(b.textContent); b.parentElement.style.setProperty("--v", isFinite(v) ? Math.min(100, v) : 0); });
  }
  const obs = new MutationObserver(ms => { for (const m of ms) { if (m.target.closest?.("#monitor")) pintarMonitor(); else pintarJuegos(m.target.nodeType === 1 ? m.target : m.target.parentElement); } });
  ["#juegos", "#recientes", "#locales", "#monitor"].forEach(s => { const el = $(s); if (el) obs.observe(el, { childList: true, subtree: true, characterData: true }); });
  pintarJuegos(); pintarMonitor();

  /* ---------- pasos en Conectar ---------- */
  const tarjetaCon = $("#conectar .tarjeta");
  if (tarjetaCon && !$(".rxm-pasos")) {
    const p = document.createElement("div"); p.className = "rxm-pasos";
    p.innerHTML = "<div><b>1</b>Abre REX en el PC</div><div><b>2</b>Entra en Celular</div><div><b>3</b>Escanea el QR o pon el PIN</div>";
    tarjetaCon.before(p);
  }

  /* ---------- botón y hoja de estilo ---------- */
  const barra = $("#barra");
  if (barra && !$("#rxmEstilo")) {
    const bt = document.createElement("button"); bt.id = "rxmEstilo"; bt.setAttribute("aria-label", "Estilo y fondo");
    bt.innerHTML = '<svg viewBox="0 0 24 24"><path d="M12 3a9 9 0 1 0 0 18c1.1 0 1.5-.8 1.5-1.5 0-.4-.2-.8-.4-1.1-.3-.3-.4-.7-.4-1.1 0-.8.7-1.5 1.5-1.5H16a5 5 0 0 0 5-5c0-4.4-4-7.8-9-7.8z"/><circle cx="7.5" cy="11" r="1"/><circle cx="10.5" cy="7" r="1"/><circle cx="15" cy="7.5" r="1"/></svg>';
    bt.onclick = abrirHoja; barra.append(bt);
  }
  function abrirHoja() {
    const d = document.createElement("dialog"); d.className = "hoja rxm-hoja";
    const sinVivo = POCA_RAM ? " disabled title=\"Este teléfono tiene poca RAM\"" : "";
    d.innerHTML = `<div class="tarjeta">
      <small>Estilo</small><h2>Fondo de REX</h2>
      <div class="rxm-fondos">${FONDOS.map(([id, n]) => `<button data-f="${id}" aria-pressed="${id === cfg.fondo}" style="background-image:url('${base}fondos/${id}.jpg')"><span>${n}</span></button>`).join("")}</div>
      <small style="margin-top:6px">Cómo se ve el fondo</small>
      <div class="rxm-seg"><button data-m="imagen">Imagen</button><button data-m="vivo"${sinVivo}>Animado</button><button data-m="simple">Simple</button></div>
      <p class="ayuda" id="rxmAyuda"></p>
      <label class="rxm-sw">Movimiento suave y animaciones <input type="checkbox" id="rxmMov"></label>
      <label class="rxm-sw">Efecto cristal (gasta más batería) <input type="checkbox" id="rxmCri"></label>
      <button class="b primario ancho" value="ok">Listo</button></div>`;
    document.body.append(d);
    const ayuda = { imagen: "El fondo del PC como imagen. Casi no gasta RAM ni batería.", vivo: "El fondo se mueve de verdad, como en el PC. Usa más batería; se para solo mientras juegas.", simple: "Solo colores. Lo más ligero." };
    const pinta = () => {
      d.querySelectorAll("[data-f]").forEach(b => b.setAttribute("aria-pressed", b.dataset.f === cfg.fondo));
      d.querySelectorAll("[data-m]").forEach(b => b.setAttribute("aria-pressed", b.dataset.m === cfg.modo));
      d.querySelector("#rxmAyuda").textContent = ayuda[cfg.modo] + (POCA_RAM ? " (Animado no está disponible: el teléfono tiene poca RAM.)" : "");
      d.querySelector("#rxmMov").checked = !!cfg.movimiento; d.querySelector("#rxmCri").checked = !!cfg.cristal;
    };
    d.addEventListener("click", e => {
      const f = e.target.closest("[data-f]"), m = e.target.closest("[data-m]");
      if (f) { cfg.fondo = f.dataset.f; if (cfg.modo === "simple") cfg.modo = "imagen"; }
      else if (m && !m.disabled) cfg.modo = m.dataset.m;
      else if (e.target.value === "ok" || e.target === d) return d.close();
      else return;
      cfg.manual = true; guardar(); aplicar(); pinta(); if (navigator.vibrate) navigator.vibrate(6);
    });
    d.querySelector("#rxmMov").onchange = e => { cfg.movimiento = e.target.checked; cfg.manual = true; guardar(); aplicar(); };
    d.querySelector("#rxmCri").onchange = e => { cfg.cristal = e.target.checked; cfg.manual = true; guardar(); aplicar(); };
    d.addEventListener("close", () => d.remove());
    pinta(); d.showModal();
  }

  aplicar();
  window.RexMovilDiseno = { poner(c) { Object.assign(cfg, c || {}); guardar(); aplicar(); }, config: () => Object.assign({}, cfg), abrir: abrirHoja, FONDOS, version: "1.0.0" };
})();
