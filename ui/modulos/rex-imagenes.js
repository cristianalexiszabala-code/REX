// REX · Copyright (C) 2026 CAZU · Licencia GPL-3.0-or-later (ver LICENSE).
// Traducir el texto dibujado en las imágenes de un juego: tarjeta en «Traducir», junto a la de la pantalla.
// Lo pesado está en src-tauri/src/imagenes.rs y rex-imagenes/.
/* global JUEGOS, trCarpeta, idiomas, configTr, faltaClave, abrirDetalle */
(function (root) {
  "use strict";
  const T = root.__TAURI__, pag = document.getElementById("pag-traducir");
  if (!pag || !T) return;
  const inv = (c, a) => T.core.invoke(c, a);
  const tr = s => root.RexIdioma?.t?.(s) ?? s;
  const con = (s, o) => tr(s).replace(/\{(\w)\}/g, (_, k) => o[k]);
  const esc = s => String(s).replace(/[&<>"]/g, c => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" }[c]));
  const E = s => esc(tr(s));
  const DE_A_POCO = 12;

  // carpeta elegida · v: lo que dice Rust · ev: último aviso del trabajo · filas: las de la galería.
  let carpeta = "", v = null, ev = null, error = "", turno = 0, filas = [], totalFilas = 0, ocupado = false;

  const t = document.createElement("div");
  t.className = "tarjeta"; t.id = "riTarjeta";
  t.innerHTML = `<h2>Traducir las imágenes del juego</h2>
    <p class="ayuda">Para el texto que viene dibujado: botones, carteles y menús. REX lo lee, lo borra y escribe la traducción encima. Usa el idioma y el traductor de arriba.</p>
    <div data-estado aria-live="polite"></div><div data-galeria></div><div data-pie></div>`;
  const $ = s => t.querySelector(s);

  const css = document.createElement("style");
  css.textContent = `#riTarjeta{margin-top:18px}.ri-lista{display:grid;grid-template-columns:repeat(auto-fill,minmax(330px,1fr));gap:12px;margin:12px 0}
    .ri-una{border:1px solid var(--line);border-radius:12px;padding:10px;display:flex;flex-direction:column;gap:8px;min-width:0}
    .ri-par{display:grid;grid-template-columns:1fr 1fr;gap:8px}.ri-par figure{margin:0;min-width:0}.ri-par figcaption{font-size:12px;opacity:.7;margin-bottom:4px}
    .ri-ver{display:block;width:100%;height:110px;padding:0;border:1px solid var(--line);border-radius:8px;background:repeating-conic-gradient(#8883 0 25%,transparent 0 50%) 0 0/16px 16px;cursor:zoom-in;overflow:hidden}
    .ri-ver img{width:100%;height:100%;object-fit:contain;display:block}
    .ri-nombre{font-size:12px;opacity:.7;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}
    .ri-una .interruptor{margin:0}.ri-texto{display:flex;flex-direction:column;gap:3px}.ri-texto small{opacity:.7;white-space:pre-line;overflow-wrap:anywhere}
    .ri-texto textarea{width:100%;resize:vertical;font:inherit;color:inherit}.ri-apagada .ri-despues{opacity:.4}
    .ri-grande{position:fixed;inset:0;z-index:1000;background:#000d;display:flex;align-items:center;justify-content:center;border:0;padding:24px;cursor:zoom-out}
    .ri-grande img{max-width:100%;max-height:100%;object-fit:contain}
    #riTarjeta button:focus-visible,#riTarjeta textarea:focus-visible{outline:2px solid var(--accent);outline-offset:2px}`;
  document.head.append(css);

  function colocar() {
    const rp = document.getElementById("rpTarjeta");
    if (rp) { if (rp.nextElementSibling !== t) rp.after(t); } else if (t.parentNode !== pag) pag.append(t);
  }

  const juego = () => (typeof JUEGOS !== "undefined" ? JUEGOS.find(j => j.carpeta === carpeta) : null);
  const nombre = () => juego()?.nombre || carpeta.split(/[\\/]/).filter(Boolean).pop() || "";
  const p = (s, color) => `<p class="ayuda" style="margin:8px 0${color ? `;color:var(--${color})` : ""}">${esc(s)}</p>`;
  const boton = (que, texto, sec) => `<button class="boton${sec ? " sec" : ""}" type="button" data-q="${que}" ${ocupado ? "disabled" : ""}>${E(texto)}</button>`;
  const otroIdioma = () => v.leidas > 0 && (v.origen !== idiomas().origen || v.destino !== idiomas().destino);

  function estadoHtml() {
    let c = error ? p(tr(error), "bad") : "";
    if (!carpeta) return c + p(tr("Elige arriba el juego para buscar texto en sus imágenes."));
    if (!v) return c || p(tr("Mirando las imágenes del juego…"));
    if (v.trabajando) {
      const e = ev || { fase: "trabajando", hechas: v.leidas, total: v.total, con_texto: v.con_texto };
      const bajando = e.fase === "bajando";
      const linea = bajando ? tr("Bajando el lector de imágenes (27 MB)…") : con("{a} de {b} imágenes · {c} con texto", { a: e.hechas, b: e.total, c: e.con_texto });
      const pct = e.total ? Math.round(e.hechas / e.total * 100) : 0;
      return c + `${bajando ? "" : `<progress max="100" value="${pct}" style="width:100%"></progress>`}${p(linea)}${p(tr("Si abres un juego, REX espera y sigue al cerrarlo."))}<div class="botones">${boton("parar", "Parar", true)}</div>`;
    }
    if (v.no === "motor") return c + p(tr("En este juego REX no puede cambiar las imágenes. Prueba «Traducir lo que sale en pantalla»."));
    if (v.no?.startsWith("trampas:")) return c + p(con("Este juego usa anti-trampas ({n}): REX no le pone nada para no arriesgar tu cuenta.", { n: v.no.slice(8) }), "warn");
    if (v.no === "otra") return c + p(tr("Este juego ya tiene otro programa que cambia su imagen (como ReShade o DXVK). REX no lo reemplaza."), "warn");
    if (v.motor === "directx" && !v.total && !v.leidas) {
      return c + p(tr("En este juego REX aprende las imágenes mientras juegas. Actívalo en «Mejorar texturas», juega unos minutos y vuelve."))
        + (juego() ? `<div class="botones">${boton("texturas", "Ir a Mejorar texturas", true)}</div>` : "");
    }
    if (!v.total && !v.por_leer) return c + p(tr("No encontré imágenes en este juego."));
    const faltan = Math.max(0, v.total - v.leidas);
    if (v.leidas) c += p(con("{a} de {b} imágenes miradas · {c} con texto", { a: v.leidas, b: v.total, c: v.con_texto }));
    if (v.por_leer) c += p(tr("Para ver sus imágenes, REX abre el juego un momento sin ventana."));
    if (!v.lector) c += p(tr("La primera vez REX baja el lector de imágenes (27 MB)."));
    const texto = !v.leidas || otroIdioma() ? "Buscar texto en las imágenes" : faltan || v.por_leer ? "Seguir buscando" : "";
    if (texto) c += `<div class="botones">${boton("buscar", texto, v.puestas > 0)}</div>`;
    return c;
  }

  function pieHtml() {
    if (!v || v.trabajando || v.no || !carpeta) return "";
    let c = "";
    const n = v.traducibles;
    const poner = n > 0 && n !== v.puestas;
    if (poner) c += `<button class="boton" type="button" data-q="poner" ${ocupado ? "disabled" : ""}>${esc(con(n === 1 ? "Poner 1 imagen en el juego" : "Poner {n} imágenes en el juego", { n }))}</button>`;
    if (v.puestas) c += boton("quitar", "Quitar del juego", true);
    if (!c) return "";
    return (v.puestas ? p(con(v.puestas === 1 ? "El juego tiene 1 imagen traducida." : "El juego tiene {n} imágenes traducidas.", { n: v.puestas }), "ok") : "")
      + `<div class="botones" style="flex-wrap:wrap;gap:8px">${c}</div>` + p(tr("Los originales quedan guardados: con «Quitar del juego» todo vuelve a como estaba."));
  }

  function pintar() {
    colocar();
    $("[data-estado]").innerHTML = estadoHtml();
    $("[data-pie]").innerHTML = pieHtml();
    const g = $("[data-galeria]");
    g.hidden = !v || v.trabajando;
  }

  // ---- galería ----

  const vistas = new IntersectionObserver(l => l.forEach(x => {
    if (!x.isIntersecting) return;
    vistas.unobserve(x.target);
    cargarMuestra(x.target);
  }), { rootMargin: "250px" });

  async function cargarMuestra(b) {
    const yo = carpeta, img = b.querySelector("img");
    try {
      const url = await inv("imagenes_muestra", { carpeta: yo, clave: b.dataset.clave, traducida: b.dataset.ver === "1" });
      if (yo === carpeta) img.src = url;
    } catch (e) { img.alt = String(e); }
  }

  function tarjetaDe(f) {
    const d = document.createElement("div");
    d.className = "ri-una"; d.dataset.clave = f.clave;
    llenar(d, f);
    return d;
  }

  function llenar(d, f) {
    d.classList.toggle("ri-apagada", !f.usar);
    const figura = (lado, ver) => `<figure class="${ver ? "ri-despues" : ""}"><figcaption>${E(lado)}</figcaption><button class="ri-ver" type="button" data-clave="${esc(f.clave)}" data-ver="${ver}" aria-label="${E("Ver en grande")}: ${E(lado)}"><img alt="" data-no-traducir></button></figure>`;
    d.innerHTML = `<div class="ri-nombre" title="${esc(f.clave)}" data-no-traducir>${esc(f.clave.split("/").pop())}</div>
      <div class="ri-par">${figura("Antes", 0)}${figura("Después", 1)}</div>
      ${f.dudosa ? `<p class="ayuda" style="margin:0;color:var(--warn)">${E("Mírala antes de usarla")}</p>` : ""}
      <div class="interruptor"><div>${E("Usar esta imagen")}</div><button class="switch${f.usar ? " on" : ""}" type="button" role="switch" data-usar aria-checked="${f.usar}" aria-label="${E("Usar esta imagen")}"></button></div>
      ${f.bloques.map(b => `<label class="ri-texto"><small data-no-traducir>${esc(b.texto)}</small><textarea class="entrada" rows="${Math.min(4, Math.max(1, (b.traduccion || "").split("\n").length))}" data-no-traducir placeholder="${E("Sin traducir")}">${esc(b.traduccion)}</textarea></label>`).join("")}`;
    d.querySelectorAll(".ri-ver").forEach(b => { vistas.observe(b); b.onclick = () => grande(b); });
    d.querySelector("[data-usar]").onclick = () => cambiar(d, f, !f.usar);
    d.querySelectorAll("textarea").forEach(x => (x.onchange = () => cambiar(d, f, f.usar)));
  }

  function grande(b) {
    const src = b.querySelector("img").src;
    if (!src) return;
    const c = document.createElement("button");
    c.type = "button"; c.className = "ri-grande"; c.setAttribute("aria-label", tr("Cerrar"));
    c.innerHTML = `<img alt="" data-no-traducir>`;
    c.firstChild.src = src;
    const cerrar = () => { c.remove(); removeEventListener("keydown", tecla, true); b.focus(); };
    const tecla = e => { if (e.key === "Escape") { e.preventDefault(); e.stopPropagation(); cerrar(); } };
    c.onclick = cerrar; addEventListener("keydown", tecla, true);
    document.body.append(c); c.focus();
  }

  // Un cambio detrás de otro: guardar no se cruza con guardar.
  let cola = Promise.resolve();
  function cambiar(d, f, usar) {
    const traducciones = [...d.querySelectorAll("textarea")].map(x => x.value), yo = carpeta;
    f.usar = usar;
    d.classList.toggle("ri-apagada", !usar);
    const s = d.querySelector("[data-usar]"); s.classList.toggle("on", usar); s.setAttribute("aria-checked", usar);
    cola = cola.then(async () => {
      try {
        const n = await inv("imagenes_cambiar", { carpeta: yo, clave: f.clave, usar, traducciones });
        if (yo !== carpeta) return;
        Object.assign(f, n); error = "";
        const b = d.querySelector('.ri-ver[data-ver="1"]'); await cargarMuestra(b);
      } catch (e) { if (yo !== carpeta) return; error = String(e); }
      await leer();
    });
  }

  async function masFilas() {
    const yo = turno, de = carpeta;
    try {
      const r = await inv("imagenes_lista", { carpeta: de, desde: filas.length, cuantas: DE_A_POCO });
      if (yo !== turno || de !== carpeta) return;
      totalFilas = r.total;
      const lista = $(".ri-lista");
      for (const f of r.filas) { filas.push(f); lista.append(tarjetaDe(f)); }
      $("[data-mas]").hidden = filas.length >= totalFilas;
    } catch (e) { error = String(e); pintar(); }
  }

  function galeria() {
    filas = []; totalFilas = 0;
    const g = $("[data-galeria]");
    if (!v?.con_texto || v.trabajando) { g.innerHTML = ""; return; }
    g.innerHTML = `<div class="ri-lista"></div><div class="botones" data-mas hidden>${boton("mas", "Ver más", true)}</div>`;
    masFilas();
  }

  // ---- estado ----

  /** Vuelve a preguntar cómo va; con `todo`, también rehace la galería. */
  async function leer(todo) {
    const yo = todo ? ++turno : turno, de = carpeta;
    if (!de) { v = null; if (todo) galeria(); return pintar(); }
    try {
      const n = await inv("imagenes_ver", { carpeta: de });
      if (yo !== turno || de !== carpeta) return;
      v = n;
    } catch (e) { if (yo !== turno || de !== carpeta) return; error = String(e); v = null; }
    pintar();
    if (todo) galeria();
  }

  function elegido() {
    const c = typeof trCarpeta === "string" ? trCarpeta : "";
    if (c === carpeta) return pintar();
    carpeta = c; v = null; ev = null; error = "";
    $("[data-galeria]").innerHTML = "";
    pintar();
    leer(true);
  }

  async function accion(que) {
    const de = carpeta;
    if (que === "mas") return masFilas();
    if (que === "texturas") {
      const j = juego(); if (!j) return;
      abrirDetalle(j.id);
      root.RexLateral?.abrirPestana("rendimiento");
      // La tarjeta de texturas tarda un momento en mirar el juego.
      setTimeout(() => document.getElementById("detTexturas")?.scrollIntoView({ behavior: "smooth", block: "center" }), 400);
      return;
    }
    if (que === "parar") return inv("imagenes_parar");
    error = "";
    try {
      if (que === "buscar") {
        if (faltaClave()) return;
        ev = null;
        await inv("imagenes_buscar", { carpeta: de, nombre: nombre(), cfg: configTr(), ...idiomas() });
        if (de === carpeta && v) { v.trabajando = true; pintar(); }
        return;
      }
      // En DirectX, poner la .dll de REX se avisa antes.
      if (que === "poner" && v.falta_dll && !await root.RexDialogo.preguntar({ titulo: tr("¿Activar en este juego?"), texto: tr("REX pone un archivo (d3d11.dll) en la carpeta del juego para ver y cambiar sus imágenes, y se quita con un botón. Úsalo solo en juegos de un jugador.").replace("d3d11.dll", v.dll || "d3d11.dll"), si: tr("Activar"), no: tr("Cancelar") })) return;
      if (!await root.RexDialogo.juegoCerrado(de)) return;
      ocupado = true; pintar();
      await cola;
      await inv(que === "poner" ? "imagenes_poner" : "imagenes_quitar", { carpeta: de });
    } catch (e) { error = String(e); }
    ocupado = false;
    if (de === carpeta) await leer(true);
  }

  t.addEventListener("click", e => { const b = e.target.closest("[data-q]"); if (b && !b.disabled) accion(b.dataset.q); });

  T.event.listen("imagenes", ({ payload: e }) => {
    if (e.carpeta !== carpeta) return;
    ev = e;
    if (e.fase === "bajando" || e.fase === "trabajando") {
      if (v) { if (!v.trabajando) { v.trabajando = true; $("[data-galeria]").innerHTML = ""; } pintar(); }
      return;
    }
    error = e.fase === "error" ? e.mensaje : "";
    leer(true);
  });
  // Al volver de jugar puede haber imágenes nuevas.
  T.event.listen("juego-cerrado", () => { if (carpeta && !v?.trabajando) leer(true); });

  // El juego y los idiomas se eligen arriba.
  for (const f of ["llenarJuegosTr", "analizarTraduccion"]) {
    const antes = root[f];
    if (antes) root[f] = (...a) => { const r = antes(...a); elegido(); return r; };
  }
  const sel = document.getElementById("trJuego");
  sel?.addEventListener("change", elegido);
  ["trOrigen", "trDestino"].forEach(id => document.getElementById(id)?.addEventListener("change", () => pintar()));
  // La tarjeta de la pantalla aparece un poco después: esta va pegada a ella.
  new MutationObserver(colocar).observe(pag, { childList: true });

  colocar(); pintar(); elegido();
  root.RexImagenes = { elegido };
})(window);
