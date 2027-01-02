// REX · Copyright (C) 2026 CAZU · Licencia GPL-3.0-or-later (ver LICENSE).
// Tarjeta «Mejorar texturas» en la ficha de cada juego (pestaña Rendimiento).
(function () {
  "use strict";
  const T = window.__TAURI__;
  if (!T) return;
  const inv = (c, a) => T.core.invoke(c, a);
  const tr = s => window.RexIdioma?.t?.(s) ?? s;
  const con = (s, o) => tr(s).replace(/\{(\w)\}/g, (_, k) => o[k]);
  const esc = s => String(s).replace(/[&<>"]/g, c => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" }[c]));
  const E = s => esc(tr(s));
  const peso = b => (b >= 1073741824 ? (b / 1073741824).toFixed(1).replace(".", ",") + " GB" : Math.max(1, Math.round(b / 1048576)) + " MB");

  // j: juego de la ficha · v: lo que dice Rust · ev: último aviso del trabajo de este juego.
  let j = null, v = null, ev = null, error = "", turno = 0, maxima = false;
  const caja = () => document.getElementById("detTexturas");

  function falta(s) {
    const min = Math.round(s / 60);
    if (min < 1) return tr("Queda menos de 1 minuto");
    return min < 60 ? con("Quedan unos {n} min", { n: min }) : con("Quedan unas {h} h {m} min", { h: Math.floor(min / 60), m: min % 60 });
  }

  function trabajandoHtml() {
    const e = ev || { fase: "trabajando", hechas: v.hechas, total: v.total, saltadas: 0, nuevas: 0, segundos: 0 };
    let barra = "", linea;
    if (e.fase === "bajando") linea = tr("Bajando el programa que redibuja (45 MB)…");
    else {
      const pct = e.total ? Math.min(100, Math.round((e.hechas + e.saltadas) / e.total * 100)) : 0;
      barra = `<progress max="100" value="${pct}" style="width:100%"></progress>`;
      linea = con("{a} de {b} imágenes", { a: e.hechas, b: e.total });
      // Sin 30 segundos de datos no hay cuenta fiable.
      if (e.segundos >= 30 && e.nuevas > 0) linea += " · " + falta(e.segundos / e.nuevas * Math.max(0, e.total - e.hechas - e.saltadas));
    }
    return `${barra}<p class="ayuda" style="margin:6px 0">${esc(linea)}</p>
      <p class="ayuda" style="margin:6px 0">${E("Puedes seguir usando el PC. Si abres un juego, REX espera y sigue al cerrarlo.")}</p>
      <div class="botones"><button class="boton sec mini2" data-t="parar">${E("Parar y seguir después")}</button></div>`;
  }

  function calidadHtml() {
    return `<select class="entrada" style="width:auto;flex:none" data-t="calidad" aria-label="${E("Calidad")}">
      <option value="">${E("Normal (recomendada)")}</option><option value="1"${maxima ? " selected" : ""}>${E("Máxima (mucho más lenta)")}</option></select>`;
  }

  function avisos() {
    const pantalla = Math.round(screen.height * (window.devicePixelRatio || 1));
    return (v.alto_tipico && v.alto_tipico >= pantalla ? `<p class="ayuda" style="margin:6px 0;color:var(--warn)">${E("Las imágenes de este juego ya son del tamaño de tu pantalla: casi no se notaría.")}</p>` : "")
      + (v.programa ? "" : `<p class="ayuda" style="margin:6px 0">${E("La primera vez REX baja el programa que redibuja (45 MB).")}</p>`);
  }

  const p = (s, color) => `<p class="ayuda" style="margin:6px 0${color ? ";color:var(--" + color + ")" : ""}">${esc(s)}</p>`;
  const boton = (t, s, sec) => `<div class="botones" style="margin-top:8px"><button class="boton${sec ? " sec" : ""} mini2" data-t="${t}">${E(s)}</button></div>`;

  const hayReescalado = () => document.getElementById("detReescalado")?.hidden === false;

  // Motores sin camino propio: se dice por qué no y qué sí mejora la imagen.
  function noHtml() {
    const razon = v.no?.startsWith("trampas:") ? con("Este juego usa anti-trampas ({n}): REX no le pone nada para no arriesgar tu cuenta.", { n: v.no.slice(8) })
      : v.no === "otra" ? tr("Este juego ya tiene otro programa que cambia su imagen (como ReShade o DXVK). REX no lo reemplaza.")
      : tr("Este juego no deja cambiar sus imágenes por otras más grandes.");
    // Sin .exe no hay tarjeta de reescalado: entonces no se ofrece.
    return p(razon) + `<div data-reescalado${hayReescalado() ? "" : " hidden"}>${p(tr("Lo que sí puedes usar es el reescalado: da más nitidez a la imagen completa."))}${boton("reescalado", "Ver reescalado", true)}</div>`;
  }

  // Unity y Unreal con DirectX 12: el gancho no ve nada. Se les puede pedir el 11.
  const juegoAhora = () => (typeof JUEGOS !== "undefined" && JUEGOS.find(x => x.id === j.id)) || j;
  const marcado = () => (juegoAhora().tecnologias || []).includes(v.dx11);
  const noVe = () => v.puesto && !v.total && !v.hechas && (v.jugado ? !v.jugado.miradas && !v.jugado.filtros && !v.jugado.error : (juegoAhora().ultima_vez || 0) > v.puesto_desde);

  function dx12Html() {
    const dice = p(tr("Este juego dibuja con DirectX 12 y REX no ve sus imágenes."), "warn");
    // Desde una tienda, el juego se vuelve a abrir por ella y lo que pide REX no le llega.
    if (/^(steam|epic):/.test(juegoAhora().tienda || "")) {
      return dice + p(con("Se abre desde Steam o Epic y REX no le puede pedir DirectX 11: añade {a} en sus opciones de lanzamiento.", { a: v.dx11 === "dx11_unity" ? "-force-d3d11" : "-dx11" }));
    }
    return (noVe() ? dice : "") + `<label class="ayuda" style="display:flex;gap:8px;align-items:center;margin:6px 0"><input type="checkbox" data-t="dx11"${marcado() ? " checked" : ""}> ${E("Abrirlo con DirectX 11")}</label>`
      + p(tr("Si no abre o va peor, quítala."));
  }

  // DirectX 11: primero hay que jugar un rato para que REX vea las imágenes.
  function directxHtml() {
    if (!v.puesto && !v.hechas) {
      return p(tr("En este juego REX aprende las imágenes mientras juegas y después las redibuja al doble de detalle. Tus archivos originales no se tocan.")) + boton("activar", "Activar en este juego");
    }
    let c = "";
    const dx12 = v.dx11 && v.puesto && (noVe() || marcado()) ? dx12Html() : "";
    if (dx12 && noVe()) return dx12 + boton("usar", "Quitar de este juego", true);
    c += dx12;
    if (v.puesto && v.jugado?.error) c += p(tr("Este juego no dejó que REX mirara sus imágenes:") + " " + v.jugado.error, "warn");
    else if (v.puesto && !v.jugado) c += p(tr("Listo. Juega unos minutos y vuelve aquí. Si al volver sigue este mensaje, el juego no usa DirectX 9 ni 11 y no se puede."));
    else if (v.puesto && !v.total) c += p(tr("REX todavía no ha visto imágenes para mejorar. Juega un rato más, pasando por distintas partes."));
    else if (v.puesto && v.hechas === v.total) c += p(tr("Lo que viste al jugar ya está mejorado. Si juegas partes nuevas, vuelve para mejorar lo nuevo."));
    if (!v.total && v.puesto) return c + boton("usar", "Quitar de este juego", true);
    return c;
  }

  function html() {
    let c = `<b>🖼 ${E("Mejorar texturas")}</b>`;
    if (error) c += `<p class="ayuda" style="margin:6px 0;color:var(--bad)">${esc(error)}</p>`;
    if (v.trabajando) return c + trabajandoHtml();
    if (v.motor === "no" || v.no) return c + noHtml();
    if (v.motor === "directx") { c += directxHtml(); if (!v.total) return c; }
    const quedan = Math.max(0, v.total - v.hechas);
    if (!v.hechas) {
      return c + `${v.motor === "directx" ? "" : p(tr("REX redibuja las imágenes al doble de detalle. Tus archivos originales no se tocan."))}
        <p class="ayuda" style="margin:6px 0">${v.por_leer ? E("Para ver sus imágenes, REX abre el juego un momento sin ventana.") : esc(con("{n} imágenes por mejorar", { n: quedan }))}</p>${avisos()}
        <div class="botones" style="flex-wrap:wrap;gap:6px">${calidadHtml()}<button class="boton mini2" data-t="mejorar">${E("Mejorar texturas")}</button>
        ${v.motor === "directx" && v.puesto ? `<button class="boton sec mini2" data-t="usar">${E("Quitar de este juego")}</button>` : ""}</div>`;
    }
    const saltadas = ev?.fase === "lista" ? ev.saltadas : 0;
    c += `<div class="interruptor"><div>${E("Usar las texturas mejoradas")}<small>${esc(con("{a} de {b} imágenes", { a: v.hechas, b: v.total }))} · ${peso(v.espacio)}</small></div>
      <button class="switch${v.puesto ? " on" : ""}" data-t="usar" role="switch" aria-checked="${v.puesto}" aria-label="${E("Usar las texturas mejoradas")}"></button></div>`;
    if (saltadas) c += `<p class="ayuda" style="margin:6px 0">${esc(con("{n} imágenes se quedaron como estaban.", { n: saltadas }))}</p>`;
    else if (quedan) c += avisos();
    return c + `<div class="botones" style="flex-wrap:wrap;gap:6px;margin-top:8px">
      ${quedan && !saltadas ? `${calidadHtml()}<button class="boton mini2" data-t="mejorar">${esc(con("Seguir mejorando (faltan {n})", { n: quedan }))}</button>` : ""}
      <button class="boton sec mini2" data-t="borrar">${E("Borrar las mejoradas")}</button></div>`;
  }

  function dibujar() {
    const c = caja(); if (!c) return;
    c.hidden = !v && !error;
    if (c.hidden) return;
    c.innerHTML = v ? html() : `<b>🖼 ${E("Mejorar texturas")}</b><p class="ayuda" style="color:var(--bad)">${esc(error)}</p>`;
    c.querySelectorAll("button[data-t]").forEach(b => (b.onclick = () => accion(b.dataset.t, b)));
    const s = c.querySelector("select[data-t]"); if (s) s.onchange = () => (maxima = !!s.value);
    const m = c.querySelector("input[data-t=dx11]"); if (m) m.onchange = () => abrirCon11(m.checked);
  }

  async function cargar() {
    const yo = ++turno, de = j;
    try {
      const n = await inv("texturas_ver", { carpeta: de.carpeta });
      if (yo !== turno || j !== de) return;
      v = n;
    } catch (e) { if (yo !== turno) return; error = String(e); }
    dibujar();
  }

  // Se guarda con el juego, como las demás opciones de cómo abrirlo.
  function abrirCon11(si) {
    const otras = (juegoAhora().tecnologias || []).filter(t => !t.startsWith("dx11_"));
    return window.editarJuego(j.id, { tecnologias: si ? [...otras, v.dx11] : otras });
  }

  async function accion(que, boton) {
    const de = j; error = "";
    try {
      if (que === "parar") { boton.disabled = true; await inv("texturas_parar"); return; }
      boton.disabled = true;
      if (que === "mejorar") { ev = null; await inv("texturas_mejorar", { carpeta: de.carpeta, maxima }); }
      if (que === "reescalado") { boton.disabled = false; document.getElementById("detReescalado")?.scrollIntoView({ behavior: "smooth", block: "center" }); return; }
      // Pone una .dll en el juego: se avisa antes.
      if (que === "activar" && !await window.RexDialogo.preguntar({ titulo: tr("¿Activar en este juego?"), texto: con("REX pone un archivo ({d}) en la carpeta del juego para ver y cambiar sus imágenes, y se quita con un botón. Úsalo solo en juegos de un jugador.", { d: v.dll }), si: tr("Activar"), no: tr("Cancelar") })) { boton.disabled = false; return; }
      if (que === "activar") await inv("texturas_usar", { carpeta: de.carpeta, si: true });
      if (que === "usar") {
        await inv("texturas_usar", { carpeta: de.carpeta, si: !v.puesto });
        if (v.puesto && marcado()) await abrirCon11(false);
      }
      if (que === "borrar") {
        if (!await window.RexDialogo.preguntar({ titulo: tr("¿Borrar las texturas mejoradas?"), texto: tr("El juego vuelve a verse como siempre. Para tenerlas otra vez habrá que rehacerlas."), si: tr("Borrar"), no: tr("Cancelar") })) { boton.disabled = false; return; }
        await inv("texturas_borrar", { carpeta: de.carpeta }); ev = null;
        if (marcado()) await abrirCon11(false);
      }
    } catch (e) { error = String(e); }
    if (j === de) await cargar();
  }

  function pintar(juego) {
    const c = caja(); if (!c) return;
    if (j?.carpeta !== juego.carpeta) { v = null; ev = null; error = ""; maxima = false; c.hidden = true; }
    j = juego;
    cargar();
  }

  T.event.listen("texturas", ({ payload: e }) => {
    if (!j || e.carpeta !== j.carpeta) return;
    ev = e;
    if (e.fase === "bajando" || e.fase === "trabajando") {
      if (v) { v.trabajando = true; dibujar(); }
      return;
    }
    error = e.fase === "error" ? e.mensaje : "";
    cargar();
  });

  // La tarjeta de reescalado puede aparecer después que esta.
  const re = document.getElementById("detReescalado");
  if (re) new MutationObserver(() => { const d = caja()?.querySelector("[data-reescalado]"); if (d) d.hidden = re.hidden; }).observe(re, { attributes: true, attributeFilter: ["hidden"] });

  // Al volver de jugar puede haber imágenes nuevas.
  T.event.listen("juego-cerrado", () => { if (j && !v?.trabajando) cargar(); });

  const antes = window.abrirDetalle;
  window.abrirDetalle = id => { antes(id); const juego = JUEGOS.find(x => x.id === id); if (juego) pintar(juego); };
})();
