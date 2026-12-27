// REX · Copyright (C) 2026 CAZU · Licencia GPL-3.0-or-later (ver LICENSE).
// Portada, fondo y logo de cada juego: se completan solos (uno a uno) y la persona puede poner los suyos.
// Rust guarda y busca (arte_*); aquí solo se pide y se pinta.
(function (root) {
"use strict";
const MAX_FONDOS = 12, MAX_ARCHIVO = 8 * 1024 * 1024;
const LADO = { portada: 900, fondo: 1920, logo: 800 };
const NOMBRE = { portada: "Portada", fondo: "Fondo", logo: "Logo" };
const ORIGEN = { juego: "Del juego", steam: "Steam", vndb: "VNDB", mia: "Tuya", quitada: "Quitada", "": "Sin imagen" };
const VELO = "linear-gradient(90deg, rgba(6,4,12,.92), rgba(6,4,12,.74) 45%, rgba(6,4,12,.22))";

const marcas = {};            // id → { portada, fondo, logo, buscado, internet, v }
const blobs = new Map();      // "id|tipo" → { v, p, url }; el orden del Map es el de último uso
const fallos = new Set(), hechos = new Set();
let listada = false, corriendo = false, delInicio = null, ventana = null;

const hay = o => !!o && o !== "quitada";
const juego = id => JUEGOS.find(x => x.id === id);
// Sin los ajustes leídos todavía no se sale a internet: puede que la persona lo tenga apagado.
const conInternet = () => !root.RexAjustes ? true : !!root.RexAjustes.v && root.RexAjustes.v["jg.arteInternet"] !== false;

/* ---------- imágenes como blob ---------- */
function soltar(k) { const e = blobs.get(k); if (!e) return; blobs.delete(k); e.p.then(u => u && setTimeout(() => URL.revokeObjectURL(u), 5000)); } // lo ya pintado la sigue usando un momento
function url(id, tipo) {
  const m = marcas[id], k = id + "|" + tipo;
  if (!m || !hay(m[tipo])) { soltar(k); return Promise.resolve(null); }
  let e = blobs.get(k);
  if (e && e.v === m.v) { blobs.delete(k); blobs.set(k, e); return e.p; }
  soltar(k);
  e = { v: m.v, url: null };
  e.p = invoke("arte_leer", { id, tipo }).then(b => (e.url = URL.createObjectURL(new Blob([b]))), () => { if (blobs.get(k) === e) blobs.delete(k); return null; });
  blobs.set(k, e);
  if (tipo === "fondo") {
    const fondos = [...blobs.keys()].filter(x => x.endsWith("|fondo"));
    let sobran = fondos.length - MAX_FONDOS;
    for (const x of fondos) { if (sobran <= 0) break; const i = x.slice(0, -6); if (i !== abierto && i !== delInicio && x !== k) { soltar(x); sobran--; } }
  }
  return e.p;
}

/* ---------- pintar ---------- */
// Tarjeta sin portada: el logo en vez de las iniciales.
function tarjeta(j) {
  const m = marcas[j.id];
  if (!m || !hay(m.logo)) return null;
  const e = blobs.get(j.id + "|logo"), lista = e && e.v === m.v && e.url;
  if (!lista) setTimeout(() => url(j.id, "logo").then(u => u && document.querySelectorAll("img[data-arte-logo]").forEach(i => { if (i.dataset.arteLogo === j.id) i.src = u; })));
  return `<img class="ar-tlogo" alt="" data-arte-logo="${esc(j.id)}"${lista ? ` src="${e.url}"` : ""}>`;
}
function pintarTarjeta(j) {
  const t = document.querySelector(`#juegos .juego[data-id="${CSS.escape(j.id)}"] .tapa`);
  if (!t) return;
  t.style.cssText = tapa(j);
  t.innerHTML = j.portada ? "" : tarjeta(j) ?? esc(iniciales(j.nombre));
}
function logoCabecera() {
  let i = $("#detLogo");
  if (!i) { i = document.createElement("img"); i.id = "detLogo"; i.alt = ""; i.hidden = true; $("#detNombre").before(i); }
  return i;
}
async function cabecera(j) {
  const cab = $("#detalle"), luz = $("#cjLuz"), logo = logoCabecera();
  cab.classList.remove("ar-con-fondo");
  luz.style.cssText = tapa(j);
  if (logo.dataset.id !== j.id) { logo.hidden = true; logo.removeAttribute("src"); logo.dataset.id = j.id; }
  const [f, l] = await Promise.all([url(j.id, "fondo"), url(j.id, "logo")]);
  if (abierto !== j.id) return;
  if (f) { luz.style.backgroundImage = `${VELO}, url("${f}")`; cab.classList.add("ar-con-fondo"); }
  logo.hidden = !l;
  if (l) logo.src = l; else logo.removeAttribute("src");
}
async function inicio(j) {
  const h = document.querySelector("#pag-inicio .heroe");
  if (!h) return;
  delInicio = j.id;
  if (h.dataset.arte !== j.id) { h.classList.remove("ar-fondo"); h.dataset.arte = j.id; }
  const p = $("#heroePortada");
  if (p && !j.portada) { const t = tarjeta(j); if (t) p.innerHTML = t; }
  const f = await url(j.id, "fondo");
  if (delInicio !== j.id) return;
  if (f) h.style.setProperty("--ar-img", `url("${f}")`);
  h.classList.toggle("ar-fondo", !!f);
}
// La tarjeta «Seguir jugando» del Inicio nuevo (rex-pantallas.js). Si la persona le puso su banner, se respeta.
async function seguir(seccion, j) {
  if (!seccion || !j || root.RexPortadas?.tiene(j, "banner")) return;
  const f = await url(j.id, "fondo");
  if (!f || !seccion.isConnected) return;
  seccion.style.setProperty("--ar-img", `url("${f}")`);
  seccion.classList.add("ar-fondo");
}
function repintar(j) {
  pintarTarjeta(j);
  if (abierto === j.id) {
    $("#detPortada").style.cssText = tapa(j);
    $("#detPortada").textContent = j.portada ? "" : iniciales(j.nombre);
    cabecera(j);
  }
  if (delInicio === j.id) pintarInicio();
}
// Respuesta de arte_auto o arte_poner: { juego, arte }. Una respuesta vieja no pisa una más nueva.
function aplicar(r) {
  if (!r?.juego || !r.arte) return;
  const id = r.juego.id;
  if (marcas[id] && r.arte.v < marcas[id].v) return;
  marcas[id] = r.arte;
  const j = juego(id);
  if (!j) return;
  Object.assign(j, r.juego);
  repintar(j);
  if (ventana?.id === id) ventana.pintar();
}

/* ---------- lista y búsqueda automática ---------- */
async function cargar() {
  if (!TAURI) return;
  let todas;
  try { todas = await invoke("arte_lista"); } catch (e) { return; }
  listada = true;
  for (const [id, m] of Object.entries(todas || {})) if (!marcas[id] || m.v >= marcas[id].v) marcas[id] = m;
  for (const j of JUEGOS) if (!j.portada && hay(marcas[j.id]?.logo)) pintarTarjeta(j);
  const a = abierto && juego(abierto);
  if (a) cabecera(a);
  if (delInicio) pintarInicio();
}
function pendiente(net) {
  const falta = j => { const m = marcas[j.id]; if (!m || !m.buscado) return true; return net && !m.internet && (!m.fondo || !m.logo || (!m.portada && !j.portada)); };
  const sirve = j => !fallos.has(j.id) && !hechos.has(j.id + "|" + net) && falta(j);
  const a = abierto && juego(abierto);
  return a && sirve(a) ? a : JUEGOS.find(sirve);
}
async function automatico() {
  if (!TAURI || corriendo) return;
  corriendo = true;
  try {
    if (!listada) await cargar();
    // De uno en uno, y nunca con un juego abierto (al cerrarlo, la biblioteca se recarga y se sigue).
    while (listada && !jugando.size) {
      const net = conInternet(), j = pendiente(net);
      if (!j) break;
      hechos.add(j.id + "|" + net);
      try { aplicar(await invoke("arte_auto", { id: j.id, internet: net })); } catch (e) { fallos.add(j.id); }
    }
  } finally { corriendo = false; }
}

/* ---------- ventana «Imágenes del juego» ---------- */
async function achicar(archivo, tipo) {
  const bmp = await createImageBitmap(archivo);
  const e = Math.min(1, LADO[tipo] / Math.max(bmp.width, bmp.height));
  const c = document.createElement("canvas"); c.width = Math.max(1, Math.round(bmp.width * e)); c.height = Math.max(1, Math.round(bmp.height * e));
  const g = c.getContext("2d"); g.imageSmoothingQuality = "high"; g.drawImage(bmp, 0, 0, c.width, c.height);
  bmp.close();
  return c.toDataURL("image/webp", .88);
}
function abrir(id) {
  const j = juego(id);
  if (!j) return;
  ventana?.d.close();
  const d = document.createElement("dialog");
  d.className = "ar-dlg"; d.setAttribute("aria-labelledby", "arTit");
  d.innerHTML = `<header><div><h2 id="arTit">Imágenes del juego</h2><small data-no-traducir>${esc(j.nombre)}</small></div><button type="button" class="boton sec mini" data-a="cerrar" aria-label="Cerrar">✕</button></header>
    <p class="ar-aviso" role="status" hidden></p>
    <div class="ar-tres">${Object.keys(NOMBRE).map(t => `<section data-t="${t}"><h3>${NOMBRE[t]}</h3><div class="ar-vista"></div><small class="ar-origen"></small>
      <div class="ar-bot"><button type="button" class="boton mini" data-a="elegir">Elegir archivo…</button><button type="button" class="boton sec mini" data-a="auto">La automática</button>${t === "portada" ? "" : '<button type="button" class="boton sec mini" data-a="quitar">Quitar</button>'}</div></section>`).join("")}</div>
    <div class="ar-buscar"><h3>Buscar en internet</h3><form><input class="entrada" aria-label="Nombre del juego" maxlength="200"><button class="boton">Buscar</button></form><div class="ar-res" aria-live="polite"></div></div>
    <input type="file" accept="image/*,.ico" hidden>`;
  document.body.append(d);
  const q = d.querySelector("form input"), res = d.querySelector(".ar-res"), archivo = d.querySelector("input[type=file]"), nota = d.querySelector(".ar-aviso");
  q.value = j.nombre;
  let tipoArchivo = "portada", ocupada = false, turno = 0;
  const avisar = (texto, mal) => { nota.textContent = texto; nota.hidden = !texto; nota.classList.toggle("mal", !!mal); };
  const marcaDe = () => marcas[id] || { portada: "", fondo: "", logo: "" };

  async function pintar() {
    const m = marcaDe(), ahora = juego(id) || j;
    for (const s of d.querySelectorAll("section[data-t]")) {
      const t = s.dataset.t, vista = s.querySelector(".ar-vista");
      const de = t === "portada" ? m.portada || (ahora.portada_propia ? "mia" : ahora.portada ? "juego" : "") : m[t];
      s.querySelector(".ar-origen").textContent = ORIGEN[de] ?? de;
      const u = t === "portada" ? ahora.portada : await url(id, t);
      vista.replaceChildren();
      if (u) { const i = new Image(); i.alt = ""; i.src = u; vista.append(i); }
    }
  }
  async function poner(tipo, cambio) {
    if (ocupada) return;
    ocupada = true; d.classList.add("ocupada"); avisar("Guardando…");
    try {
      let r = await invoke("arte_poner", { id, tipo, datos: null, url: null, quitar: false, ...cambio });
      aplicar(r);
      // Volver a la automática y no queda ninguna guardada: se busca ahora mismo.
      const vuelve = !cambio.datos && !cambio.url && !cambio.quitar;
      if (vuelve && !r.arte[tipo] && !(tipo === "portada" && r.juego.portada)) { avisar("Buscando…"); aplicar(await invoke("arte_auto", { id, internet: conInternet() })); }
      avisar("✓ Listo");
    } catch (e) { avisar(String(e), true); }
    ocupada = false; d.classList.remove("ocupada");
  }
  archivo.onchange = async () => {
    const f = archivo.files[0]; archivo.value = "";
    if (!f) return;
    if (f.size > MAX_ARCHIVO) return avisar("La imagen pesa más de 8 MB; elige una más ligera", true);
    let datos;
    try { datos = await achicar(f, tipoArchivo); } catch (e) { return avisar("No pude leer esa imagen. Prueba con un PNG o JPG.", true); }
    poner(tipoArchivo, { datos });
  };

  function fila(juegoRes, tipo, lista) {
    const buenas = (lista || []).filter(x => /^https:\/\//.test(x.mini) && /^https:\/\//.test(x.grande));
    if (!buenas.length) return null;
    const caja = document.createElement("div"); caja.className = "ar-fila ar-" + tipo;
    caja.innerHTML = `<small>${NOMBRE[tipo]}</small><div></div>`;
    for (const img of buenas) {
      const b = document.createElement("button"); b.type = "button"; b.title = "Usar esta imagen"; b.setAttribute("aria-label", "Usar esta imagen");
      const i = new Image(); i.alt = ""; i.loading = "lazy"; i.src = img.mini; i.onerror = () => b.remove();
      b.append(i); b.onclick = () => poner(tipo, { url: img.grande });
      caja.lastElementChild.append(b);
    }
    return caja;
  }
  const estado = texto => { const p = document.createElement("p"); p.className = "ayuda"; p.textContent = texto; res.replaceChildren(p); };
  d.querySelector("form").onsubmit = async e => {
    e.preventDefault();
    const nombre = q.value.trim(), mio = ++turno;
    if (!nombre) return;
    const sinRed = "Sin internet. Conéctate y vuelve a buscar.";
    if (!navigator.onLine) return estado(sinRed);
    estado("Buscando…");
    let todos;
    try { todos = await invoke("arte_opciones", { id, nombre }); } catch (err) { if (mio === turno) estado(navigator.onLine ? String(err) : sinRed); return; }
    if (mio !== turno) return;
    const cajas = (todos || []).map(o => {
      const filas = [fila(o, "portada", o.portadas), fila(o, "fondo", o.fondos), fila(o, "logo", o.logos)].filter(Boolean);
      if (!filas.length) return null;
      const c = document.createElement("div"); c.className = "ar-juego";
      c.innerHTML = `<p><b data-no-traducir>${esc(o.nombre)}</b> <span class="chip">${esc(o.sitio)}</span></p>`;
      c.append(...filas);
      return c;
    }).filter(Boolean);
    if (cajas.length) res.replaceChildren(...cajas); else estado("No encontré imágenes con ese nombre. Prueba con otro.");
  };
  d.addEventListener("click", e => {
    if (e.target === d) return d.close();
    const b = e.target.closest("[data-a]"); if (!b) return;
    const a = b.dataset.a, t = b.closest("section")?.dataset.t;
    if (a === "cerrar") d.close();
    else if (ocupada) return;
    else if (a === "elegir") { tipoArchivo = t; archivo.click(); }
    else if (a === "auto") poner(t, {});
    else if (a === "quitar") poner(t, { quitar: true });
  });
  d.addEventListener("close", () => { d.remove(); if (ventana?.d === d) ventana = null; });
  ventana = { id, d, pintar };
  d.showModal();
  pintar();
}

const estilo = document.createElement("style");
estilo.textContent = `
#detLogo{display:block;max-width:min(360px,100%);max-height:96px;object-fit:contain;filter:drop-shadow(0 4px 14px rgba(0,0,0,.45))}
#detLogo[hidden],.juego-corto #detLogo{display:none}
.cab-juego.ar-con-fondo .cj-luz{inset:0;filter:none;opacity:1;-webkit-mask:none;mask:none;border-radius:inherit;background-size:cover;background-position:center}
.cab-juego.ar-con-fondo:has(#detMas[open]) .cj-luz{clip-path:none}
.cab-juego.ar-con-fondo .cj-info>:is(h1,.ruta,.ayuda){color:#fff;text-shadow:0 2px 8px rgba(0,0,0,.8)}
.cab-juego.ar-con-fondo :is(.cj-info :is(.chips,.rpt-estado) .chip,#detCerrar,#detMas>summary,.portada-btns .boton){background:rgba(10,8,18,.72);color:#fff;border-color:rgba(255,255,255,.3)}
.cab-juego.ar-con-fondo .cj-info :is(.chips,.rpt-estado) .chip.on{border-color:var(--accent)}
#pag-inicio .rxi-seguir.ar-fondo{background-image:${VELO},var(--ar-img);background-size:cover;background-position:center;color:#fff}
#pag-inicio .rxi-seguir.ar-fondo::before,#pag-inicio .rxi-seguir.ar-fondo>.rxi-banner{display:none}
#pag-inicio .rxi-seguir.ar-fondo :is(h2,.rxi-et){color:#fff;text-shadow:0 2px 8px rgba(0,0,0,.8)}
#pag-inicio .rxi-seguir.ar-fondo :is(.rxi-chip,.rxi-b:not(.p)){background:rgba(10,8,18,.72);color:#fff;border-color:rgba(255,255,255,.3)}
#pag-inicio .heroe.ar-fondo{background-image:${VELO},var(--ar-img);background-size:cover;background-position:center;color:#fff}
#pag-inicio .heroe.ar-fondo :is(h2,p){color:#fff;text-shadow:0 2px 8px rgba(0,0,0,.8)}
#pag-inicio .heroe.ar-fondo .boton.sec{background:rgba(10,8,18,.72);color:#fff;border-color:rgba(255,255,255,.3)}
.juego .tapa .ar-tlogo,#heroePortada .ar-tlogo{position:absolute;left:9%;top:16%;width:82%;height:56%;object-fit:contain;filter:drop-shadow(0 4px 14px rgba(0,0,0,.6))}
.juego .tapa .ar-tlogo{z-index:1}
.ar-dlg{margin:auto;width:min(960px,94vw);max-height:92vh;overflow:auto;padding:22px;border:1px solid var(--line);border-radius:var(--radius);background:var(--panel-solid);color:var(--text)}
.ar-dlg::backdrop{background:rgba(6,3,14,.72)}
.ar-dlg header{display:flex;justify-content:space-between;gap:12px;align-items:start;margin-bottom:12px}
.ar-dlg h2,.ar-dlg h3{margin:0}.ar-dlg header small,.ar-origen,.ar-fila>small{color:var(--muted)}
.ar-aviso{margin:0 0 12px;padding:9px 13px;border-radius:var(--radius-sm);border:1px solid var(--line);border-left:4px solid var(--ok);position:sticky;top:-22px;z-index:2;background:var(--panel-solid)}
.ar-aviso.mal{border-left-color:var(--bad)}
.ar-tres{display:grid;grid-template-columns:repeat(3,minmax(0,1fr));gap:16px}
.ar-tres section{display:grid;gap:8px;align-content:start}
.ar-vista{height:190px;display:grid;place-items:center;border-radius:var(--radius-sm);border:1px solid var(--line);overflow:hidden;background:repeating-conic-gradient(#3a3646 0 25%,#2a2634 0 50%) 0/20px 20px}
.ar-vista img{width:100%;height:190px;object-fit:contain;min-width:0}
.ar-bot{display:flex;flex-wrap:wrap;gap:6px}
.ar-dlg.ocupada .ar-bot,.ar-dlg.ocupada .ar-res{opacity:.5;pointer-events:none}
.ar-buscar{margin-top:20px;border-top:1px solid var(--line);padding-top:16px}
.ar-buscar form{display:flex;gap:8px;margin:10px 0}.ar-buscar form input{flex:1;min-width:0}
.ar-juego p{margin:14px 0 6px}
.ar-fila>div{display:flex;gap:8px;overflow-x:auto;padding:4px 2px 8px}
.ar-fila button{flex:none;padding:0;border:2px solid var(--line);border-radius:var(--radius-sm);overflow:hidden;cursor:pointer;background:#2a2634}
.ar-fila button:is(:hover,:focus-visible){border-color:var(--accent)}
.ar-fila img{display:block;height:96px;min-width:60px;max-width:240px;object-fit:contain}
.ar-portada img{height:140px}
`;
document.head.append(estilo);

root.RexArte = { cargar, automatico, cabecera, inicio, seguir, tarjeta, abrir };
})(window);
