// REX · Copyright (C) 2026 CAZU · Licencia GPL-3.0-or-later (ver LICENSE).
// Taller de portadas (v0.40): tarjeta en «Herramientas» de cada juego para hacerle una portada propia, y la
// tarjeta de «Celular» con el resultado de la prueba de Wi-Fi que se hace desde el teléfono.
(function (root) {
  "use strict";
  const T = root.__TAURI__, S = root.RexSala, { $, $$, esc, tr, inv, imagen, dibujarPortada, guardarImagen, lengua } = S.u;
  const W = 600, H = 800, mal = e => root.aviso(String(e), "var(--bad)");
  const FILTROS = [["", "Normal"], ["grayscale(1) contrast(1.15)", "Blanco y negro"], ["sepia(.75) saturate(1.2)", "Antigua"], ["saturate(1.7) contrast(1.1)", "Viva"], ["hue-rotate(200deg) saturate(1.1)", "Fría"], ["brightness(.6) contrast(1.2)", "Oscura"]];
  const MARCOS = [["", "Sin marco"], ["fino", "Fino"], ["neon", "Neón"], ["dorado", "Dorado"], ["carta", "Carta"], ["pixel", "Pixel"]];
  const LETRAS = [['800 {n}px "Segoe UI",system-ui,sans-serif', "Fuerte"], ['700 {n}px Georgia,"Times New Roman",serif', "Clásica"], ['700 {n}px Consolas,"Courier New",monospace', "Máquina"], ['700 {n}px "Segoe Print","Comic Sans MS",cursive', "A mano"]];
  const PEGAS = ["⭐", "❤️", "🔥", "👑", "🏆", "💎", "✨", "🌙", "🌸", "⚔️", "🛡️", "🐉", "🐱", "👻", "💀", "🎮", "🇪🇸", "💯"];
  const FONDOS = [["#6b4bff", "#1a1038"], ["#ff5f8f", "#3a0f3f"], ["#12c2a9", "#062a3a"], ["#ffb347", "#6a1f2b"], ["#3d7bff", "#0a1230"], ["#3b3b46", "#0c0c12"]];
  const primera = id => { try { return localStorage.getItem("rex.taller." + id); } catch (e) { return null; } }; // la portada de antes de entrar al taller
  const ult = (q, k) => { const o = q.slice(); o.push(k); return o; };

  function abrirTaller(j) {
    const original = primera(j.id) || j.portada || "", o = { base: original ? "actual" : "fondo", fondo: 0, zoom: 1, dx: 0, dy: 0, filtro: "", marco: "", color: "#a27bff", titulo: original ? "" : j.nombre, letra: 0, tam: 62, tcolor: "#ffffff", ty: 690, sombra: true, pegas: [] };
    let img = null, propia = null, agarra = null, sel = -1; const d = document.createElement("dialog"); d.className = "rt-taller"; d.setAttribute("aria-label", tr("Taller de portadas"));
    const elige = (k, l) => `<div class="rs-chips">${l.map(([v, n]) => `<button data-${k}="${esc(v)}">${n}</button>`).join("")}</div>`;
    d.innerHTML = `<div class="rt-lienzo"><canvas width="${W}" height="${H}"></canvas><p class="ayuda">Arrastra la foto, el título o las pegatinas. Con la rueda cambias el tamaño.</p></div><div class="rt-panel"><h2>Taller de portadas</h2>
      <h3>Imagen</h3><div class="rs-chips"><button data-base="actual" ${original ? "" : "disabled"}>La del juego</button><button data-base="propia">Una mía…</button>${FONDOS.map((f, i) => `<button class="rt-color" data-fondo="${i}" aria-label="${tr("Fondo de color")} ${i + 1}" style="background:linear-gradient(135deg,${f[0]},${f[1]})"></button>`).join("")}</div><input type="file" accept="image/*" hidden>
      <h3>Filtro</h3>${elige("filtro", FILTROS)}<h3>Marco</h3>${elige("marco", MARCOS)}<label class="rt-fila">Color del marco <input type="color" data-c="color" value="${o.color}"></label>
      <h3>Título</h3><input class="entrada" data-t maxlength="60" placeholder="Sin título" value="${esc(o.titulo)}">${elige("letra", LETRAS.map((l, i) => [i, l[1]]))}<label class="rt-fila">Tamaño <input type="range" min="28" max="130" value="${o.tam}" data-n></label><label class="rt-fila">Color <input type="color" data-c="tcolor" value="${o.tcolor}"></label>
      <h3>Pegatinas</h3><div class="rt-pegas">${PEGAS.map(p => `<button data-pega="${p}">${p}</button>`).join("")}</div><button class="boton sec mini" data-quita hidden>Quitar la pegatina elegida</button>
      <div class="botones rs-arriba"><button class="boton" data-ok>Usar en REX</button><button class="boton sec" data-png>Guardar como imagen</button>${primera(j.id) ? '<button class="boton sec" data-antes>Volver a la original</button>' : ""}<button class="boton sec" data-x>Cerrar</button></div></div>`;
    document.body.append(d); d.showModal(); d.onclose = () => d.remove();
    const c = $("canvas", d), g = c.getContext("2d");
    const lineas = () => { // el título en varias líneas, las que hagan falta
      g.font = LETRAS[o.letra][0].replace("{n}", o.tam); const l = []; let a = "";
      for (const p of o.titulo.trim().split(/\s+/)) { const b = a ? a + " " + p : p; if (a && g.measureText(b).width > W - 70) { l.push(a); a = p; } else a = b; } if (a) l.push(a); return l;
    };
    function pinta(limpio) {
      g.setTransform(1, 0, 0, 1, 0, 0); g.clearRect(0, 0, W, H); g.filter = o.filtro || "none";
      const i = o.base === "propia" ? propia : o.base === "actual" ? img : null;
      if (i) { const e = Math.max(W / i.width, H / i.height) * o.zoom, w = i.width * e, h = i.height * e, mx = Math.max(0, (w - W) / 2), my = Math.max(0, (h - H) / 2); o.dx = Math.max(-mx, Math.min(mx, o.dx)); o.dy = Math.max(-my, Math.min(my, o.dy)); g.drawImage(i, (W - w) / 2 + o.dx, (H - h) / 2 + o.dy, w, h); }
      else { const f = FONDOS[o.fondo], q = g.createLinearGradient(0, 0, W, H); q.addColorStop(0, f[0]); q.addColorStop(1, f[1]); g.fillStyle = q; g.fillRect(0, 0, W, H); }
      g.filter = "none"; g.textAlign = "center"; g.textBaseline = "middle";
      const l = lineas(); if (l.length) {
        const alto = o.tam * 1.12, y = o.ty - (l.length - 1) * alto / 2; if (i) { const s = g.createLinearGradient(0, y - alto * 1.6, 0, o.ty + l.length * alto); s.addColorStop(0, "rgba(0,0,0,0)"); s.addColorStop(.5, "rgba(0,0,0,.55)"); s.addColorStop(1, "rgba(0,0,0,0)"); g.fillStyle = s; g.fillRect(0, 0, W, H); }
        g.shadowColor = "rgba(0,0,0,.7)"; g.shadowBlur = 14; g.shadowOffsetY = 4; g.fillStyle = o.tcolor; l.forEach((t, k) => g.fillText(t, W / 2, y + k * alto, W - 40)); g.shadowColor = "transparent"; g.shadowBlur = g.shadowOffsetY = 0;
      }
      o.pegas.forEach((p, k) => { g.font = `${p.t}px "Segoe UI Emoji","Noto Color Emoji",system-ui`; g.fillStyle = "#fff"; g.fillText(p.e, p.x, p.y); if (!limpio && k === sel) { g.strokeStyle = "#fff"; g.lineWidth = 3; g.setLineDash([10, 8]); g.strokeRect(p.x - p.t * .62, p.y - p.t * .62, p.t * 1.24, p.t * 1.24); g.setLineDash([]); } });
      marco(); $("[data-quita]", d).hidden = sel < 0;
    }
    function marco() {
      const k = o.color; g.strokeStyle = k;
      if (o.marco === "fino") { g.lineWidth = 8; g.strokeRect(18, 18, W - 36, H - 36); }
      if (o.marco === "neon") { g.shadowColor = k; g.lineWidth = 7; for (const b of [40, 22, 10]) { g.shadowBlur = b; g.beginPath(); g.roundRect(22, 22, W - 44, H - 44, 28); g.stroke(); } g.shadowBlur = 0; g.shadowColor = "transparent"; g.strokeStyle = "#fff"; g.lineWidth = 2; g.stroke(); }
      if (o.marco === "dorado") { const q = g.createLinearGradient(0, 0, W, H); ["#fff3b8", "#d99a2b", "#fff0a8", "#a86a14", "#ffe08a"].forEach((x, i) => q.addColorStop(i / 4, x)); g.strokeStyle = q; g.lineWidth = 26; g.strokeRect(13, 13, W - 26, H - 26); g.lineWidth = 3; g.strokeRect(38, 38, W - 76, H - 76); }
      if (o.marco === "carta") { g.fillStyle = k; g.beginPath(); g.rect(0, 0, W, H); g.roundRect(26, 26, W - 52, H - 52, 30); g.fill("evenodd"); g.strokeStyle = "rgba(255,255,255,.65)"; g.lineWidth = 3; g.beginPath(); g.roundRect(26, 26, W - 52, H - 52, 30); g.stroke(); }
      if (o.marco === "pixel") { const n = 20; for (let x = 0; x < W; x += n) for (const y of [0, H - n]) { g.fillStyle = x / n % 2 ? "#fff" : k; g.fillRect(x, y, n, n); g.fillStyle = k; g.fillRect(x, y ? y - n : n, n, n); } for (let y = 0; y < H; y += n) for (const x of [0, W - n]) { g.fillStyle = y / n % 2 ? "#fff" : k; g.fillRect(x, y, n, n); } }
    }
    const marca = () => { for (const [k, v] of [["base", o.base], ["fondo", o.base === "fondo" ? o.fondo : -1], ["filtro", o.filtro], ["marco", o.marco], ["letra", o.letra]]) $$(`[data-${k}]`, d).forEach(b => { b.classList.toggle("on", b.dataset[k] === String(v)); b.setAttribute("aria-pressed", b.dataset[k] === String(v)); }); pinta(); };
    const punto = e => { const r = c.getBoundingClientRect(); return [(e.clientX - r.left) * W / r.width, (e.clientY - r.top) * H / r.height]; };
    c.onpointerdown = e => {
      const [x, y] = punto(e); sel = o.pegas.findLastIndex(p => Math.abs(p.x - x) < p.t * .6 && Math.abs(p.y - y) < p.t * .6); const enT = o.titulo.trim() && Math.abs(y - o.ty) < Math.max(40, lineas().length * o.tam * .6);
      agarra = { que: sel >= 0 ? "pega" : enT ? "titulo" : "foto", x, y }; c.setPointerCapture(e.pointerId); pinta();
    };
    c.onpointermove = e => { if (!agarra) return; const [x, y] = punto(e), mx = x - agarra.x, my = y - agarra.y; agarra.x = x; agarra.y = y; if (agarra.que === "pega") { o.pegas[sel].x += mx; o.pegas[sel].y += my; } else if (agarra.que === "titulo") o.ty = Math.max(40, Math.min(H - 40, o.ty + my)); else { o.dx += mx; o.dy += my; } pinta(); };
    c.onpointerup = c.onpointercancel = () => (agarra = null);
    c.onwheel = e => { e.preventDefault(); const f = e.deltaY < 0 ? 1.08 : 1 / 1.08; if (sel >= 0) o.pegas[sel].t = Math.max(36, Math.min(420, o.pegas[sel].t * f)); else o.zoom = Math.max(1, Math.min(4, o.zoom * f)); pinta(); };
    const archivo = $("input[type=file]", d);
    archivo.onchange = async () => { const f = archivo.files[0]; if (!f) return; const u = URL.createObjectURL(f); const i = await imagen(u); URL.revokeObjectURL(u); if (!i) return root.aviso("No pude abrir esa imagen.", "var(--bad)"); propia = i; Object.assign(o, { base: "propia", zoom: 1, dx: 0, dy: 0 }); marca(); archivo.value = ""; };
    $("[data-t]", d).oninput = e => { o.titulo = e.target.value; pinta(); }; $("[data-n]", d).oninput = e => { o.tam = +e.target.value; pinta(); }; $$("[data-c]", d).forEach(i => (i.oninput = () => { o[i.dataset.c] = i.value; pinta(); }));
    const guardar = async (portada, texto) => { try { Object.assign(j, await inv("biblioteca_editar", { id: j.id, portada })); root.pintarBiblioteca?.(); root.abrirDetalle?.(j.id); root.aviso(texto, "var(--ok)"); d.close(); return true; } catch (e) { mal(e); } };
    d.onclick = async e => {
      const b = e.target.closest("button"); if (!b) return; const q = b.dataset;
      if ("x" in q) return d.close(); if (q.base === "propia") return archivo.click(); if (q.base) Object.assign(o, { base: q.base, zoom: 1, dx: 0, dy: 0 });
      if (q.fondo) Object.assign(o, { base: "fondo", fondo: +q.fondo }); if ("filtro" in q) o.filtro = q.filtro; if ("marco" in q) o.marco = q.marco; if (q.letra) o.letra = +q.letra;
      if (q.pega) { o.pegas = ult(o.pegas, { e: q.pega, x: W / 2 + (Math.random() - .5) * 200, y: 260 + Math.random() * 160, t: 120 }); sel = o.pegas.length - 1; } if ("quita" in q) { o.pegas.splice(sel, 1); sel = -1; }
      if ("antes" in q) { if (await guardar(primera(j.id), "Volvió la portada original.")) localStorage.removeItem("rex.taller." + j.id); return; }
      if ("png" in q || "ok" in q) {
        await pinta(true); let fuera; try { fuera = c.toDataURL("image/jpeg", .9); } catch (x) { return mal("Esa imagen no se puede guardar. Usa una de tu PC."); }
        if ("png" in q) return guardarImagen(c, j.nombre);
        if (original && !primera(j.id)) try { localStorage.setItem("rex.taller." + j.id, original); } catch (x) { if (!(await root.RexDialogo.preguntar({ titulo: "¿Cambiar la portada?", texto: "No hay espacio para guardar la original, así que no podrás volver a ella desde aquí.", si: "Cambiarla", no: "Cancelar" }))) return; }
        if (await guardar(fuera, "Portada nueva puesta.")) S.premio("portada", 10, "Hiciste una portada");
        return;
      }
      marca();
    };
    marca(); if (original) imagen(original).then(i => { img = i; if (!i && o.base === "actual") o.base = "fondo"; marca(); });
  }
  (S.extras = S.extras || []).push((p, j) => {
    const t = document.createElement("div"); t.className = "tarjeta rh-ancha"; t.id = "rtTarjeta";
    t.innerHTML = `<h2>Taller de portadas</h2><p class="ayuda">Haz tu propia portada: filtros, marcos, título y pegatinas. La original se guarda para volver a ella.</p><button class="boton">Hacer una portada</button>`; $("button", t).onclick = () => abrirTaller(j); p.append(t);
  });

  /* ---------- prueba de Wi-Fi (la hace el teléfono; aquí se ve) ---------- */
  function wifi() {
    const pag = $("#pag-celular"); if (!pag) return; let t = $("#rtWifi"); if (!t) { t = document.createElement("div"); t.className = "tarjeta"; t.id = "rtWifi"; pag.append(t); }
    let r = null; try { r = JSON.parse(localStorage.getItem("rex.wifi")); } catch (e) { /* sin medidas */ }
    t.innerHTML = `<h2>¿Aguanta tu Wi-Fi?</h2>${r ? `<p><b data-no-traducir>${Math.round(r.mbps)} Mbps</b> · <span data-no-traducir>${Math.round(r.ms)} ms</span></p><p>${root.RexWifi.consejo(r).texto}</p><p class="ayuda" data-no-traducir>${new Date(r.t).toLocaleString(lengua(), { dateStyle: "medium", timeStyle: "short" })}</p>` : ""}<p class="ayuda">En REX de tu teléfono, abre un juego del PC, toca «Comprobar y arreglar» y después «Medir mi Wi-Fi». Tarda unos 8 segundos y te dice qué calidad poner en Moonlight.</p>`;
  }
  const NIVELES = [["720p a 30", 5], ["720p a 60", 10], ["1080p a 60", 20], ["1440p a 60", 40]];
  root.RexWifi = { consejo({ mbps, temblor = 0, perdidos = 0 }) { // se usa la mitad de lo medido: el Wi-Fi sube y baja
    let n = NIVELES.findLastIndex(x => mbps / 2 >= x[1]); const mueve = temblor > 15 || perdidos > 1; if (mueve) n--; if (n < 0) return { n: -1, texto: "Tu Wi-Fi está muy justo para jugar desde el teléfono. Acércate al router o usa la red de 5 GHz." };
    return { n, texto: `Pon Moonlight en ${NIVELES[n][0]} FPS con ${NIVELES[n][1]} Mbps.${mueve ? " La señal va a saltos, por eso va un escalón más bajo." : ""}` };
  } };
  wifi();
  T?.event?.listen("wifi-medido", e => { localStorage.setItem("rex.wifi", JSON.stringify({ ...e.payload, t: Date.now() })); wifi(); root.aviso("Llegó la prueba de Wi-Fi de tu teléfono.", "var(--accent)"); });
  root.RexTaller = { abrir: abrirTaller };
})(window);
