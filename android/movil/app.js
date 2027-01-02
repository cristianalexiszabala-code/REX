// REX móvil · control remoto de REX del PC. Sin librerías: carga al instante.
// Funciona igual abierto desde el navegador (lo sirve el PC) o dentro del APK.
// Firmado: CAZU
"use strict";

const $ = s => document.querySelector(s);
const $$ = s => [...document.querySelectorAll(s)];
const esc = s => String(s ?? "").replace(/[&<>"']/g, c => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" }[c]));
// Las órdenes en marcha se cuentan: REX no se aparta para dejarle la memoria a un juego si está bajando o copiando algo.
let ordenes = 0;
const contar = p => { ordenes++; const f = () => { ordenes--; }; p.then(f, f); return p; };
const TAURI = window.__TAURI__ && Object.create(window.__TAURI__, { core: { value: Object.create(window.__TAURI__.core, {
  invoke: { value: (...a) => contar(window.__TAURI__.core.invoke(...a)) } }) } });
const EN_APK = !!TAURI || location.hostname === "tauri.localhost";
// iPhone/iPad (también iPad con aspecto de Mac). REX para iPhone: CAZU.
const EN_IOS = /iPhone|iPad|iPod/.test(navigator.userAgent) || (navigator.platform === "MacIntel" && navigator.maxTouchPoints > 1);
const PUERTO = 47800;

/* ---------------- conexión ---------------- */
const guardado = JSON.parse(localStorage.getItem("rex.pc") || "null");
let PC = guardado; // { base, llave, nombre }

function base(dir) {
  dir = dir.trim().replace(/\/+$/, "");
  if (!/^https?:\/\//.test(dir)) dir = "http://" + dir;
  const u = new URL(dir);
  if (!u.port) u.port = PUERTO;
  return u.origin;
}

// Un corte de Wi-Fi de un segundo no debe dar error: lo que solo lee se pide otra vez solo.
const SOLO_LEE = /^\/api\/hola$|_(listar|leer|estado|lista|ficha|trucos|comparar)$/;
async function pedir(ruta, cuerpo, opciones = {}) {
  try { return await pedirUna(ruta, cuerpo, opciones); }
  catch (e) {
    if (!e?.red || opciones.tiempo || opciones.signal || !SOLO_LEE.test(ruta)) throw e?.red || e;
    await new Promise(r => setTimeout(r, 700));
    try { return await pedirUna(ruta, cuerpo, opciones); } catch (e2) { throw e2?.red || e2; }
  }
}
async function pedirUna(ruta, cuerpo, opciones) {
  let r;
  try { r = await fetch(PC.base + ruta, {
    method: cuerpo === undefined ? "GET" : "POST",
    headers: { "Content-Type": "application/json", ...(PC.llave ? { Authorization: "Bearer " + PC.llave } : {}) },
    body: cuerpo === undefined ? undefined : JSON.stringify(cuerpo),
    signal: opciones.signal ?? AbortSignal.timeout(opciones.tiempo ?? 15000),
  }); } catch (e) {
    // Mensajes claros en vez de "Failed to fetch".
    if (e?.name === "AbortError" && opciones.signal) throw e;
    // Cuenta como fallo de conexión: a los 3 seguidos busca el PC otra vez (si cambió de IP).
    if (PC?.llave) fallo();
    throw e?.name === "TimeoutError" ? "El PC tardó mucho en responder. ¿REX sigue abierto en el PC?"
      : { red: "No llego al PC. Revisa que el teléfono y el PC estén en el mismo Wi-Fi y que REX esté abierto." };
  }
  fallos = 0;
  if (r.status === 401 && PC?.llave) { olvidarPC("El PC ya no reconoce este teléfono. Vuelve a emparejar."); throw "sin permiso"; }
  let j;
  try { j = await r.json(); } catch { throw `El PC respondió algo raro (${r.status}). ¿REX del PC y del teléfono son la misma versión?`; }
  if (j.error) throw j.error;
  return j;
}

/** Igual que invoke() de la app del PC: mismos nombres y argumentos. */
const invoke = (cmd, args = {}, op) => pedir("/api/llamar/" + cmd, args, op).then(j => j.ok);

function aviso(t, mal) {
  const a = $("#aviso"); a.textContent = t; a.className = "ver" + (mal ? " mal" : "");
  clearTimeout(aviso.t); aviso.t = setTimeout(() => (a.className = ""), 2600);
}

function olvidarPC(msg) {
  localStorage.removeItem("rex.pc"); PC = null; cerrarEventos();
  if (EN_APK) { entrarLocal(); if (msg) aviso(msg, true); return; }
  mostrarConectar(); if (msg) $("#msgConectar").textContent = msg;
}

/* Desconectar a mano (pedido de Qol): REX deja de buscar el PC y de avisar. La llave queda aparte (rex.pc.antes)
   para volver con un toque, sin PIN. No toca juegos ni partidas del teléfono. */
const pcDeAntes = () => { try { return JSON.parse(localStorage.getItem("rex.pc.antes") || "null"); } catch { return null; } };
function desconectarPC() {
  if (!PC?.llave) return;
  hoja(`<h2>🔌 ¿Desconectar de «${esc(PC.nombre)}»?</h2><p class="ayuda">REX deja de buscar el PC y de avisarte. Tus juegos y partidas del teléfono no se tocan. Lo conectas otra vez con un toque.</p>
    <button class="b primario ancho" data-a="si">🔌 Desconectar</button>`, a => {
    if (a !== "si" || !PC) return;
    localStorage.setItem("rex.pc.antes", JSON.stringify(PC)); localStorage.removeItem("rex.pc");
    PC = null; cerrarEventos(); clearTimeout(tReintento); JUEGOS = []; entrarLocal();
    aviso("Desconectado del PC");
  });
}
function volverAlPC() {
  const p = pcDeAntes(); if (!p?.llave) return mostrarConectar();
  PC = p; localStorage.setItem("rex.pc", JSON.stringify(p)); localStorage.removeItem("rex.pc.antes");
  localStorage.removeItem("rex.sinpc.aviso"); // lo pidió la persona: si el PC no contesta, que lo sepa
  reintento = 1000; fallos = 0; entrar("telefono");
}
function tarjetaPC() {
  const t = $("#tarjetaPC"), antes = pcDeAntes(), b = (a, x, c = "") => `<button class="b ${c}" data-pc="${a}">${x}</button>`;
  t.hidden = !EN_APK;
  t.innerHTML = PC?.llave ? `<small>Tu PC</small><b id="pcUnido">${esc(PC.nombre)}</b>${b("fuera", "🔌 Desconectar del PC")}`
    : `<small>Tu PC</small><p class="ayuda">Pasa tus partidas del PC al celular y del celular al PC, y sigue donde ibas. También usas sus trucos y traducciones desde aquí.</p>
      ${antes?.llave ? `<b id="pcUnido">${esc(antes.nombre)}</b>${b("volver", "🔗 Conectar otra vez", "primario")}${b("otro", "Conectar otro PC")}` : b("otro", "Conectar con mi PC")}`;
  window.REX_AL_DIA?.pintar();
}
document.addEventListener("click", e => {
  const a = e.target.closest("[data-pc]")?.dataset.pc;
  if (a === "fuera") desconectarPC(); else if (a === "volver") volverAlPC(); else if (a === "otro") mostrarConectar();
});

/* En la app Android se puede usar sin PC: solo la pestaña Teléfono. */
function entrarLocal() {
  $("#conectar").hidden = true; $("#app").hidden = false;
  $$("#pestanas button").forEach(b => (b.hidden = b.dataset.ir !== "telefono"));
  $("#pcNombre").textContent = "Sin PC"; $("#pcNombre").className = "chip"; tarjetaPC();
  ir("telefono");
}

function mostrarConectar() {
  $("#app").hidden = true; $("#conectar").hidden = false;
  // Si la página la sirve el PC, ya sabemos la dirección.
  const servidoPorPC = !EN_APK && location.port == PUERTO;
  $("#campoDir").hidden = servidoPorPC;
  $("#btnQR").hidden = !TAURI;
  $("#filaBuscar").hidden = !TAURI;
  if (TAURI && !$("#dir").value.trim()) buscarPC();
  $("#btnVolverLocal").hidden = !EN_APK;
  const h = new URLSearchParams(location.hash.slice(1));
  if (h.get("pin")) $("#pin").value = h.get("pin");
  if (servidoPorPC && h.get("pin")) emparejar();
  else ($("#campoDir").hidden ? $("#pin") : $("#dir")).focus();
}

let emparejando = false;
async function emparejar() {
  // El PIN sirve una sola vez: el sexto número ya conecta solo, y tocar además «Conectar» lo echaba a perder.
  if (emparejando) return;
  emparejando = true;
  try { await emparejarUna(); } finally { emparejando = false; }
}
async function emparejarUna() {
  const m = $("#msgConectar"); m.className = "msg"; m.textContent = "Conectando…";
  try {
    const b = !EN_APK && location.port == PUERTO ? location.origin : base($("#dir").value);
    PC = { base: b };
    const hola = await pedir("/api/hola", undefined, { tiempo: 4000 });
    const r = await pedir("/api/emparejar", { pin: $("#pin").value, dispositivo: nombreDispositivo() });
    PC = { base: b, llave: r.llave, nombre: hola.pc };
    localStorage.setItem("rex.pc", JSON.stringify(PC)); localStorage.removeItem("rex.pc.antes");
    history.replaceState(null, "", location.pathname); // el PIN no se queda en la barra
    entrar();
  } catch (e) {
    PC = null; m.className = "msg mal";
    m.textContent = typeof e === "string" ? e : "No encontré REX en esa dirección. ¿Está encendido el puente en el PC y estás en el mismo Wi-Fi?";
  }
}

function nombreDispositivo() {
  const ua = navigator.userAgent;
  const m = ua.match(/Android [\d.]+; ([^;)]+)/);
  if (!m && EN_IOS) return /iPad/.test(ua) || navigator.maxTouchPoints > 1 && !/iPhone/.test(ua) ? "iPad" : "iPhone";
  return (m ? m[1].replace(/ Build.*/, "") : /TV|AFT|BRAVIA/i.test(ua) ? "Tele" : "Teléfono").slice(0, 40);
}

$("#btnEmparejar").onclick = emparejar;
// v0.33.1: antes devolvía "false" con cada tecla y el navegador la cancelaba (no se podía escribir).
$("#pin").addEventListener("keydown", e => { if (e.key === "Enter") emparejar(); });
$("#pin").addEventListener("input", e => {
  const v = e.target.value.replace(/\D/g, "").slice(0, 6);
  if (v !== e.target.value) e.target.value = v;
  if (v.length === 6 && ($("#campoDir").hidden || $("#dir").value.trim())) emparejar(); // con los 6 números conecta solo
});
/* Buscar REX del PC en el mismo Wi-Fi (solo en la app: el navegador no puede). */
async function buscarPC() {
  const m = $("#msgConectar"), lista = $("#pcsEncontrados"), b = $("#btnBuscarPC");
  if (b.disabled) return;
  b.disabled = true; m.className = "msg"; m.textContent = "Buscando REX en tu Wi-Fi…"; lista.innerHTML = "";
  try {
    const r = await TAURI.core.invoke("buscar_pc");
    if (!r.mi_ip) { m.className = "msg mal"; m.textContent = "El teléfono no está en una red Wi-Fi de casa. Conéctate al mismo Wi-Fi que el PC."; return; }
    const pcs = r.encontrados;
    if (pcs.length === 1) {
      $("#dir").value = pcs[0].base;
      m.className = "msg ok"; m.textContent = `✓ Encontré «${pcs[0].pc}». Escribe el PIN que sale en REX del PC.`;
      $("#pin").focus();
    } else if (pcs.length > 1) {
      m.className = "msg ok"; m.textContent = "Encontré varios PC con REX. Toca el tuyo:";
      lista.innerHTML = pcs.map(p => `<button class="b ancho" data-base="${esc(p.base)}">💻 ${esc(p.pc)} <small>${esc(p.base.replace("http://", ""))}</small></button>`).join("");
    } else {
      m.className = "msg mal";
      m.textContent = `No encontré REX en tu Wi-Fi (tu teléfono es ${r.mi_ip}). Revisa: 1) en el PC, REX abierto y Celular encendido; 2) el PC y el teléfono en el mismo Wi-Fi, no en la red de invitados; 3) en Windows, la red del PC debe ser «Privada» (Configuración › Red e Internet › Wi-Fi › Tipo de perfil de red); si es «Pública», Windows bloquea al teléfono; 4) si tu router tiene "aislamiento de clientes" o "AP isolation", apágalo. También puedes escribir la dirección que sale en el PC.`;
    }
  } catch (e) { m.className = "msg mal"; m.textContent = "No pude buscar: " + e; }
  finally { b.disabled = false; }
}
$("#btnBuscarPC").onclick = buscarPC;
$("#pcsEncontrados").addEventListener("click", e => {
  const b = e.target.closest("[data-base]"); if (!b) return;
  $("#dir").value = b.dataset.base; $("#pcsEncontrados").innerHTML = ""; $("#pin").focus();
});

/* Leer el QR del PC con la cámara DENTRO de la página (getUserMedia + BarcodeDetector o jsQR).
   Antes se usaba el lector nativo de Tauri y en varios celulares cerraba la app al abrir la cámara. */
function cargarJsQR() {
  if (window.jsQR) return Promise.resolve();
  return new Promise((ok, mal) => { const s = document.createElement("script"); s.src = "jsqr.min.js"; s.onload = ok; s.onerror = mal; document.head.appendChild(s); });
}
async function leerQR() {
  let flujo;
  try { flujo = await navigator.mediaDevices.getUserMedia({ video: { facingMode: { ideal: "environment" } }, audio: false }); }
  catch (e) {
    throw /NotAllowed|Permission|denied/i.test(String(e?.name || e)) ? "sin permiso" : "sin cámara";
  }
  const capa = document.createElement("div"); capa.id = "capaQR";
  capa.style.cssText = "position:fixed;top:0;right:0;bottom:0;left:0;z-index:99999;background:#000;display:grid;place-items:center";
  capa.innerHTML = `<video playsinline muted style="width:100%;height:100%;object-fit:cover"></video>
    <div style="position:absolute;width:64vmin;height:64vmin;border:3px solid #fff;border-radius:18px;box-shadow:0 0 0 100vmax rgba(0,0,0,.45)"></div>
    <p style="position:absolute;top:18px;left:0;right:0;text-align:center;color:#fff;font:600 16px system-ui">Apunta al QR que sale en REX del PC</p>
    <button class="b" style="position:absolute;bottom:28px">Cancelar</button>`;
  document.body.appendChild(capa);
  const video = capa.querySelector("video");
  video.srcObject = flujo; await video.play().catch(() => {});
  const detector = "BarcodeDetector" in window ? await BarcodeDetector.getSupportedFormats().then(f => f.includes("qr_code") ? new BarcodeDetector({ formats: ["qr_code"] }) : null).catch(() => null) : null;
  if (!detector) await cargarJsQR().catch(() => {});
  const lienzo = document.createElement("canvas"), ctx = lienzo.getContext("2d", { willReadFrequently: true });
  return new Promise((listo, falla) => {
    let fin = false;
    const cerrar = () => { fin = true; flujo.getTracks().forEach(t => t.stop()); capa.remove(); document.removeEventListener("backbutton", cancelar); };
    const cancelar = () => { cerrar(); falla("cancel"); };
    capa.querySelector("button").onclick = cancelar;
    document.addEventListener("backbutton", cancelar);
    const mirar = async () => {
      if (fin) return;
      try {
        if (video.readyState >= 2) {
          let texto = null;
          if (detector) texto = (await detector.detect(video))[0]?.rawValue;
          else if (window.jsQR) {
            const w = Math.min(640, video.videoWidth), h = Math.round(w * video.videoHeight / video.videoWidth);
            lienzo.width = w; lienzo.height = h; ctx.drawImage(video, 0, 0, w, h);
            texto = jsQR(ctx.getImageData(0, 0, w, h).data, w, h, { inversionAttempts: "dontInvert" })?.data;
          } else { cerrar(); return falla("sin lector"); }
          if (texto) { cerrar(); return listo(texto); }
        }
      } catch {}
      setTimeout(mirar, 180);
    };
    mirar();
  });
}

$("#btnQR").onclick = async () => {
  try {
    const u = new URL(await leerQR());
    $("#dir").value = u.origin;
    $("#pin").value = new URLSearchParams(u.hash.slice(1)).get("pin") || "";
    emparejar();
  } catch (e) {
    if (e === "cancel") return;
    aviso(e === "sin permiso" ? "REX necesita la cámara para leer el QR (actívala en Ajustes › Apps › REX › Permisos). También puedes escribir la dirección y el PIN."
      : "No pude leer el QR. Escribe la dirección y el PIN que salen en el PC.", true);
  }
};

/* ---------------- avisos en vivo (SSE) ---------------- */
let esperaML = null;
let fuente = null, reintento = 1000, tReintento = 0, tVivo = 0, intento = 0;
// Un solo reintento pendiente a la vez (antes se acumulaban y abrían varias conexiones).
// Con un poco de azar: si se fue el router, no vuelven todos los equipos en el mismo segundo.
function reintentar() {
  clearTimeout(tReintento);
  tReintento = setTimeout(() => PC && !document.hidden && abrirEventos(), reintento * (.8 + Math.random() * .4));
  reintento = Math.min(reintento * 2, 15000);
}
// El PC late cada 10 s. Si calla 25 s, la conexión está muerta aunque Android diga que sigue abierta
// (pasa al dormir el Wi-Fi o cambiar de router): se abre otra. Un PC viejo no late: no se vigila.
let late = false;
function latido() { clearTimeout(tVivo); tVivo = setTimeout(() => { if (!PC || document.hidden || !fuente) return; estadoPC(false); cerrarEventos(); fallo(); reintento = 1000; abrirEventos(); }, 25000); }
function abrirEventos() {
  cerrarEventos(); clearTimeout(tReintento);
  const este = ++intento;
  // La llave nunca va en la URL: se pide un boleto de un solo uso (dura 60 s).
  const pc = PC;
  pedir("/api/boleto", {}).then(({ boleto }) => {
    if (PC !== pc || este !== intento || document.hidden) return;
    fuente = new EventSource(PC.base + "/api/eventos?boleto=" + encodeURIComponent(boleto));
    conectarEventos();
  }).catch(() => { if (este === intento) reintentar(); });
}
/* Si el PC cambió de dirección (el router le dio otra IP), la app lo vuelve a encontrar sola. */
let fallos = 0, buscando = false;
function fallo() { if (++fallos % 6 === 3) reencontrarPC(); }
async function reencontrarPC(avisar) {
  if (!TAURI || buscando || !PC?.nombre) return false;
  buscando = true;
  try {
    const r = await TAURI.core.invoke("buscar_pc");
    const p = (r.encontrados || []).find(x => x.pc === PC.nombre);
    if (p && p.base !== PC.base) {
      PC.base = p.base; localStorage.setItem("rex.pc", JSON.stringify(PC));
      aviso("✓ Tu PC cambió de dirección y ya lo encontré"); reintento = 1000; abrirEventos(); refrescar();
      return true;
    }
    if (avisar) aviso(p ? "Tu PC está en la misma dirección" : "No encontré tu PC en este Wi-Fi", !p);
    return !!p;
  } catch { return false; } finally { buscando = false; }
}
// Al volver el Wi-Fi se reconecta al momento (antes esperaba hasta 15 s).
addEventListener("online", () => { if (PC?.llave && !document.hidden) { reintento = 1000; abrirEventos(); refrescar(); } });
addEventListener("offline", () => PC && estadoPC(false));

/* Revisar la conexión: tocar el nombre del PC arriba. */
async function probarConexion() {
  if (!PC?.llave) return;
  const fila = (ok, t, ayuda = "") => `<p>${ok ? "✅" : "❌"} ${t}${!ok && ayuda ? `<br><small class="ayuda">${ayuda}</small>` : ""}</p>`;
  let html = fila(navigator.onLine, "El teléfono tiene red", "Activa el Wi-Fi.");
  const tiempos = []; let hola = null;
  for (let i = 0; i < 3; i++) {
    const t0 = performance.now();
    try { hola = await pedir("/api/hola", undefined, { tiempo: 4000 }); tiempos.push(performance.now() - t0); } catch { break; }
  }
  const ms = tiempos.length ? Math.round(tiempos.reduce((a, b) => a + b) / tiempos.length) : 0;
  html += fila(!!hola, hola ? `El PC «${esc(hola.pc)}» responde (REX ${esc(hola.version || "?")})` : "El PC responde",
    "En el PC: REX abierto y Celular encendido. Mismo Wi-Fi (no la red de invitados).");
  if (hola) html += fila(ms < 150, `Velocidad: ${ms} ms`, "El Wi-Fi está lento: acércate al router o usa la red de 5 GHz.");
  let llave = false; try { await pedir("/api/boleto", {}, { tiempo: 4000 }); llave = true; } catch {}
  if (hola) html += fila(llave, "El PC reconoce este teléfono", "Vuelve a emparejar con el PIN.");
  html += fila(fuente?.readyState === 1, "Avisos en vivo (progreso, juego abierto)", "Se reconectan solos; toca «Reconectar».");
  hoja(`<h2>📶 Conexión con el PC</h2><p class="ayuda">${esc(PC.base.replace("http://", ""))}</p>${html}
    <div class="fila"><button class="b primario" data-a="reconectar">↻ Reconectar</button>${TAURI ? '<button class="b" data-a="buscar">🔎 Buscar mi PC</button>' : ""}<button class="b" data-a="probar">Probar otra vez</button></div>`, async a => {
    if (a === "reconectar") { reintento = 1000; fallos = 0; abrirEventos(); refrescar(true); aviso("Reconectando…"); }
    if (a === "buscar") await reencontrarPC(true);
    if (a === "probar") probarConexion();
  });
}
$("#pcNombre").addEventListener("click", () => {
  if (!PC?.llave && pcDeAntes()) { ir("telefono"); return $("#tarjetaPC").scrollIntoView({ block: "center" }); }
  window.REX_VER ? window.REX_VER.comprobar() : probarConexion();
});
function conectarEventos() {
  fuente.onopen = () => {
    reintento = 1000; fallos = 0; estadoPC(true); window.REX_AL_CONECTAR?.(); window.REX_AL_DIA?.pronto();
    monVisto = null; monitor(!document.hidden && $(".vista.activa")?.dataset.vista === "jugar"); // si REX del PC se reinició, no sabe que miramos
  };
  fuente.onerror = () => {
    estadoPC(false); cerrarEventos(); fallo(); reintentar();
  };
  const en = (n, f) => fuente.addEventListener(n, e => { if (late || n === "latido") latido(); try { f(JSON.parse(e.data)); } catch {} });
  en("latido", () => (late = true));
  en("traduccion-progreso", pintarTraduccion);
  en("rex://monitor", pintarMonitor);
  en("mem-avance", a => progresoMem(a.total ? a.hechos / a.total : 0));
  en("mem-cerrado", () => { aviso("El juego se cerró"); estadoMem(); });
  en("juego-cerrado", () => { $("#ahoraNombre").textContent = "Ningún juego abierto"; cargarJuegos(); estadoMem(); window.REX_AL_DIA?.pronto(); });
  en("partidas-cambiaron", () => window.REX_AL_DIA?.pronto());
  en("juego-abierto", d => { if (d?.nombre) $("#ahoraNombre").textContent = d.nombre; estadoMem(); });
  en("pc-ofrece-juego", j => window.REX_ENLACE?.ofrecido(j));
  en("moonlight-resultado", r => { if (esperaML) esperaML(r); else aviso(r.texto, !r.ok); esperaML = null; });
}
function cerrarEventos() { clearTimeout(tVivo); fuente?.close(); fuente = null; }
function estadoPC(ok) {
  const c = $("#pcNombre"); c.textContent = PC?.nombre || "PC"; c.className = "chip " + (ok ? "ok" : "mal");
}
// Ahorro de batería: sin conexión en vivo cuando la app no se ve.
document.addEventListener("visibilitychange", () => {
  if (!PC) return;
  if (document.hidden) { cerrarEventos(); monitor(false); } else { abrirEventos(); refrescar(); monitor($(".vista.activa")?.dataset.vista === "jugar"); }
});

/* ---------------- navegación ---------------- */
const TITULOS = { jugar: "Jugar", trucos: "Trucos", biblioteca: "Juegos", guardados: "Partidas", traducir: "Traducir", telefono: "Teléfono", tlocal: "Traducir aquí" };
function ir(v) {
  $$(".vista").forEach(x => x.classList.toggle("activa", x.dataset.vista === v));
  $$("#pestanas button").forEach(b => b.classList.toggle("activa", b.dataset.ir === v));
  $("#titulo").textContent = TITULOS[v];
  window.REX_EVENTO?.("vista", v);
  if (v === "trucos") estadoMem();
  monitor(v === "jugar");
  if (navigator.vibrate) navigator.vibrate(8);
}
document.addEventListener("click", e => { const b = e.target.closest("[data-ir]"); if (b) ir(b.dataset.ir); });
/* Botón atrás de Android (lo llama MainActivity, kotlin/atras.txt): vuelve UN paso. "si" = ya volvió; "salir" = REX al fondo. */
let atrasFuera = 0;
window.REX_ATRAS = () => {
  if ($("#capaQR")) { document.dispatchEvent(new Event("backbutton")); return "si"; }
  if ($(".rxtu-capa, .rxf-velo")) { document.body.dispatchEvent(new KeyboardEvent("keydown", { key: "Escape", bubbles: true, cancelable: true })); return "si"; }
  const d = $$("dialog[open]").pop(); if (d) { d.close(); return "si"; }
  if (window.REX_PASE_ATRAS?.()) return "si";
  if (window.REX_JUEGO_ATRAS?.()) return "si";
  if (!$("#conectar").hidden) { $("#btnVolverLocal").click(); return "si"; }
  if ($(".vista.activa")?.dataset.vista !== "telefono") { ir("telefono"); return "si"; }
  if (Date.now() - atrasFuera < 2500) { atrasFuera = 0; return "salir"; }
  atrasFuera = Date.now(); aviso("Toca atrás otra vez para salir de REX"); return "si";
};

/* ---------------- biblioteca ---------------- */
let JUEGOS = [];
/* Portadas: se piden con la llave en la cabecera (no en la URL) y se guardan como blob. */
const PORTADAS = new Map();
function portadaUrl(j) { return PORTADAS.get(j.id) || ""; }
async function cargarPortadas(lista) {
  for (const j of lista) {
    if (!j.tiene_portada || PORTADAS.has(j.id)) continue;
    try {
      const r = await fetch(`${PC.base}/api/portada/${encodeURIComponent(j.id)}`, { headers: { Authorization: "Bearer " + PC.llave } });
      if (!r.ok) continue;
      const u = URL.createObjectURL(await r.blob());
      PORTADAS.set(j.id, u);
      document.querySelectorAll(`.juego[data-id="${CSS.escape(j.id)}"] .portada`).forEach(el => { el.style.backgroundImage = `url('${u}')`; el.textContent = ""; });
    } catch {}
  }
}
function tarjetaJuego(j) {
  const sigla = esc(j.sigla || j.nombre.slice(0, 2).toUpperCase());
  const fondo = PORTADAS.has(j.id) ? ` style="background-image:url('${portadaUrl(j)}')"` : "";
  const sub = j.motor ? esc(j.motor) : "";
  return `<button class="juego" data-id="${esc(j.id)}"><div class="portada"${fondo}>${PORTADAS.has(j.id) ? "" : sigla}</div>
    <div class="info"><b>${esc(j.nombre)}</b><small>${sub}${j.minutos_jugados ? " · " + Math.round(j.minutos_jugados / 60) + " h" : ""}</small></div></button>`;
}
/* Se carga sola al abrir o volver a la app: si el PC está apagado, avisa como mucho una vez al día.
   Lo que la persona toca y necesita el PC avisa siempre (cada botón tiene su propio aviso). */
function avisoSinPC(e) {
  const hoy = new Date().toDateString();
  try { if (localStorage.getItem("rex.sinpc.aviso") === hoy) return; localStorage.setItem("rex.sinpc.aviso", hoy); } catch {}
  aviso(e, true);
}
async function cargarJuegos(aMano) {
  try { JUEGOS = await invoke("biblioteca_listar"); } catch (e) {
    if (!PC) return; // lo desconectaron mientras se pedía
    e = String(e);
    const sinPC = /^(No llego al PC|El PC tardó)/.test(e);
    if (sinPC && !JUEGOS.length) $("#recientes").innerHTML = $("#juegos").innerHTML = `<p class="ayuda">${esc(e)}</p>`;
    return sinPC && aMano !== true ? avisoSinPC(e) : aviso(e, true);
  }
  setTimeout(() => cargarPortadas(JUEGOS), 0);
  const rec = [...JUEGOS].filter(j => j.ultima_vez).sort((a, b) => b.ultima_vez - a.ultima_vez).slice(0, 10);
  $("#recientes").innerHTML = rec.length ? rec.map(tarjetaJuego).join("") : '<p class="ayuda">Aún no has jugado nada con REX.</p>';
  pintarJuegos();
}
function pintarJuegos() {
  const f = $("#filtroJuegos").value.toLowerCase();
  const l = JUEGOS.filter(j => j.nombre.toLowerCase().includes(f)).sort((a, b) => b.favorito - a.favorito || a.nombre.localeCompare(b.nombre));
  $("#juegos").innerHTML = l.map(tarjetaJuego).join("") || '<p class="ayuda">No hay juegos. Agrégalos en REX del PC.</p>';
}
$("#filtroJuegos").oninput = pintarJuegos;
document.addEventListener("click", e => {
  const t = e.target.closest(".juego"); if (!t) return;
  const j = JUEGOS.find(x => x.id === t.dataset.id); if (j) menuJuego(j);
});

function menuJuego(j) {
  hoja(`<h2>${esc(j.nombre)}</h2>
    <button class="b primario ancho" data-a="ver">📱 Jugar aquí (el PC envía la imagen)</button>
    <button class="b ancho" data-a="jugar">▶ Abrir en el PC</button>
    <button class="b ancho" data-a="partidas">💾 Editar partidas</button>
    ${window.REX_ENLACE ? '<button class="b ancho" data-a="traer">📲 Pasar juego o partidas al teléfono</button>' : ""}
    <button class="b ancho" data-a="fav">${j.favorito ? "★ Quitar de favoritos" : "☆ Favorito"}</button>`, async a => {
    if (a === "jugar") {
      try { await invoke("juego_lanzar", { id: j.id }, { tiempo: 60000 }); aviso("Abriendo en el PC…"); $("#ahoraNombre").textContent = j.nombre; }
      catch (e) { aviso(String(e), true); }
    } else if (a === "ver") window.REX_VER.jugar(j);
    else if (a === "partidas") { abrirPartidas(j); ir("guardados"); }
    else if (a === "traer") window.REX_ENLACE.traer(j.id, j.nombre);
    else if (a === "fav") { await invoke("biblioteca_editar", { id: j.id, favorito: !j.favorito, acelerador: null, tecnologias: null, portada: null }).catch(e => aviso(String(e), true)); cargarJuegos(); }
  });
}

/* hoja inferior simple (sin librerías) */
// La clave de un .rar, .zip o .7z: solo en memoria, nunca se guarda ni se registra. null = cerró.
function pedirClave(mala) {
  return new Promise(res => {
    const d = document.createElement("dialog");
    d.className = "hoja";
    d.innerHTML = `<form class="tarjeta" method="dialog"><h2>${mala ? "Esa clave no abre" : "Este archivo tiene clave"}</h2>
      <input type="password" autocomplete="off" autocapitalize="off" spellcheck="false" placeholder="Clave" aria-label="Clave">
      <label class="verClave"><input type="checkbox">Ver la clave</label>
      <button class="b primario ancho" value="abrir">Abrir</button><button class="b ancho" value="">Cerrar</button></form>`;
    const [campo, ver] = d.querySelectorAll("input");
    ver.onchange = () => { campo.type = ver.checked ? "text" : "password"; };
    d.onclose = () => { d.remove(); res(d.returnValue === "abrir" && campo.value ? campo.value : null); };
    document.body.appendChild(d); d.showModal(); campo.focus();
  });
}

/* Toda hoja lleva arriba «‹ Volver» fijo (y «Salir» si estás jugando): antes había que bajar hasta el final. */
const abrirModal = HTMLDialogElement.prototype.showModal;
HTMLDialogElement.prototype.showModal = function () {
  if (this.classList.contains("hoja")) ponerVolver(this);
  return abrirModal.apply(this, arguments);
};
function ponerVolver(d) {
  if (d.rexVolver) return;
  d.rexVolver = true;
  const pon = () => {
    const t = d.querySelector(":scope > .tarjeta");
    if (!t || d.querySelector(":scope > .volver")) return;
    const salir = document.body.classList.contains("jugando") && window.REX_PREGUNTAR_SALIR && !t.querySelector('[data-a="salir"]');
    t.insertAdjacentHTML("afterend", `<div class="volver"><button type="button" data-volver><span aria-hidden="true">‹</span> <span>Volver</span></button>${salir ? '<button type="button" class="sale" data-salirj>Salir</button>' : ""}</div>`);
  };
  pon(); new MutationObserver(pon).observe(d, { childList: true });
  d.addEventListener("click", e => {
    const b = e.target.closest("[data-volver], [data-salirj]"); if (!b) return;
    e.stopPropagation(); d.close();
    if (b.hasAttribute("data-salirj")) window.REX_PREGUNTAR_SALIR();
  }, true);
}

function hoja(html, alElegir) {
  const d = document.createElement("dialog");
  d.className = "hoja"; d.innerHTML = `<div class="tarjeta">${html}<button class="b ancho" data-a="cerrar">Cerrar</button></div>`;
  document.body.appendChild(d); d.showModal();
  d.onclick = e => {
    const b = e.target.closest("[data-a]");
    if (e.target === d || b?.dataset.a === "cerrar") return d.close();
    if (b) { d.close(); alElegir(b.dataset.a); }
  };
  d.onclose = () => d.remove();
  d.querySelector("button:not([data-volver]):not([data-salirj])")?.focus();
}

/* ---------------- ver el juego (Sunshine en el PC + Moonlight aquí) ---------------- */
// Mando táctil + burbuja de REX ENCIMA de Moonlight (servicio Kotlin RexCapa). Los botones van
// por UDP directo al PC (mando.rs): ~120 veces por segundo, casi sin retraso.
async function jugarConMando(abrir = abrirMoonlight) {
  const inv = (c, a) => TAURI.core.invoke(c, a);
  if (!(await inv("capa_permiso").catch(() => false))) {
    return hoja(`<h2>🎮 Mando de REX encima de Moonlight</h2>
      <p class="ayuda">Para poner el mando y la burbuja ⚡ encima de Moonlight, Android pide un permiso: <b>«Mostrar sobre otras apps»</b>.</p>
      <p class="ayuda">Toca el botón, busca <b>REX</b>, enciéndelo y vuelve aquí. REX solo lo usa para el mando.</p>
      <button class="b primario ancho" data-a="permiso">Dar el permiso</button>`, a => { if (a === "permiso") inv("capa_pedir_permiso").catch(e => aviso(String(e), true)); });
  }
  let m;
  try { m = await invoke("mando_abrir", {}); }
  catch (e) { return aviso(String(e), true); }
  try { await inv("capa_abrir", { base: PC.base, llave: PC.llave, puerto: m.puerto, clave: m.clave, salida: m.salida }); }
  catch (e) { return aviso("No pude poner el mando: " + e, true); }
  aviso("🎮 Mando listo. Si no camina, toca 🚶");
  abrir();
}
const abrirMoonlight = () => {
  // iPhone: Moonlight está en la App Store (se abre con el abridor de Tauri o en Safari).
  if (EN_IOS) {
    const url = "https://apps.apple.com/app/moonlight-game-streaming/id1000551566";
    return TAURI ? TAURI.core.invoke("plugin:opener|open_url", { url }).catch(() => {}) : (location.href = url);
  }
  // App Android: el WebView no entiende «intent://» (dejaba la app en blanco). Abre Moonlight
  // directo y, si no está instalado, su página en Google Play.
  if (TAURI) return TAURI.core.invoke("abrir_app", { paquete: "com.limelight" }).catch(() => false)
    .then(ok => ok || TAURI.core.invoke("plugin:opener|open_url", { url: "market://details?id=com.limelight" }))
    .catch(() => TAURI.core.invoke("plugin:opener|open_url", { url: "https://play.google.com/store/apps/details?id=com.limelight" }))
    .catch(e => aviso("No pude abrir Google Play: " + e, true));
  // Navegador: abre Moonlight si está instalado; si no, su página en la tienda.
  location.href = "intent://#Intent;package=com.limelight;S.browser_fallback_url=" +
    encodeURIComponent("https://play.google.com/store/apps/details?id=com.limelight") + ";end";
};
/* ---------------- qué tiene que descargar el jugador ---------------- */
// Lista clara de lo que falta (todo gratis), con su botón. Se ve en Jugar hasta que esté todo
// y siempre desde «¿Qué necesito?». Moonlight no se puede detectar desde aquí: cuenta como listo
// si el PC ya tiene este teléfono emparejado o si el jugador marca «Ya lo tengo».
const RELEASES = "https://github.com/cristianalexiszabala-code/REX/releases/latest";
const abrirWeb = url => (TAURI ? TAURI.core.invoke("plugin:opener|open_url", { url }).catch(() => (location.href = url)) : window.open(url, "_blank", "noopener"));
async function necesidades() {
  let s = null;
  // Rápido: si el PC no está conectado ahora, no esperar (antes se quedaba hasta 8 s sin hacer nada).
  if (PC?.llave && $("#pcNombre")?.classList.contains("ok")) try { s = await invoke("streaming_estado", {}, { tiempo: 2500 }); } catch {}
  const ml = !!s?.telefonos?.length || localStorage.getItem("rex.tengo.moonlight") === "1";
  return [
    { id: "rex", ok: EN_APK ? true : null, t: "App REX en este teléfono", d: EN_APK ? "Ya la tienes." : EN_IOS ? "Opcional: en iPhone ya puedes usar esta página (Compartir › Agregar a inicio). La app de iPhone (.ipa en Releases, se instala con Sideloadly) suma juegos sin el PC." : "Opcional: el APK de REX (página de REX en GitHub, Releases) funciona también sin el PC.", b: EN_APK ? "" : "Descargar", url: RELEASES },
    { id: "pc", ok: !!PC?.llave, t: "REX en tu PC, conectado", d: "Abre REX en el PC › Celular › Encender, y escanea el QR o escribe el PIN.", b: PC?.llave ? "" : "Conectar", acc: () => mostrarConectar() },
    { id: "sun", ok: !!s?.cuenta, t: "Sunshine en el PC", d: s?.cuenta ? "Listo." : (s?.mensaje ? s.mensaje + " " : "") + "REX lo instala: toca «Preparar» y acepta en la pantalla del PC.", b: s?.cuenta || !PC?.llave ? "" : "Preparar", acc: () => window.REX_VER.jugar() },
    { id: "ml", ok: ml, t: "Moonlight en el teléfono o la tele", d: EN_IOS ? "Para ver y jugar en vivo los juegos del PC. Está en la App Store." : "Para ver y jugar en vivo los juegos del PC. Está en Google Play, también para Android TV.", b: ml ? "" : "Instalar", acc: abrirMoonlight, ya: !ml },
    { id: "ollama", ok: null, t: "Ollama en el PC (opcional)", d: "Solo si quieres traducir en el teléfono gratis con la IA de tu PC. Se baja de ollama.com.", b: "" },
    { id: "erpg", ok: null, t: "EasyRPG (automático)", d: "Para juegos de RPG Maker 2000/2003 en el teléfono. La app lo baja sola la primera vez que abres uno.", b: "" },
  ];
}
const filaNecesidad = n => `<div class="tarjeta" data-n="${n.id}" style="margin:6px 0"><div class="fila"><span style="flex:1">${n.ok === true ? "✅" : n.ok === false ? "⬇️" : "ℹ️"} <b>${esc(n.t)}</b></span>
  ${n.b ? `<button class="b primario" data-n-b="${n.id}">${esc(n.b)}</button>` : ""}${n.ya ? `<button class="b" data-n-ya="${n.id}">Ya lo tengo</button>` : ""}</div>
  ${n.ok === true ? "" : `<p class="ayuda">${esc(n.d)}</p>`}</div>`;
function accionesNecesidad(caja, lista, alCambiar) {
  caja.onclick = e => {
    const b = e.target.closest("[data-n-b]")?.dataset.nB, y = e.target.closest("[data-n-ya]")?.dataset.nYa;
    const n = lista.find(x => x.id === (b || y)); if (!n) return;
    if (y === "ml") { localStorage.setItem("rex.tengo.moonlight", "1"); alCambiar?.(); return; }
    if (n.acc) n.acc(); else if (n.url) abrirWeb(n.url);
  };
}
async function queNecesito() {
  const lista = await necesidades();
  hoja(`<h2>📋 Qué necesitas descargar</h2><p class="ayuda">Todo es gratis.</p><div id="hojaNecesitas">${lista.map(filaNecesidad).join("")}</div>`, () => {});
  const caja = document.querySelector("dialog.hoja:last-of-type #hojaNecesitas");
  if (caja) accionesNecesidad(caja, lista, () => caja.closest("dialog")?.close());
}
async function tarjetaNecesitas() {
  const t = $("#tarjetaNecesitas"); if (!t || localStorage.getItem("rex.necesitas.oculto") === "1") return;
  const lista = (await necesidades()).filter(n => n.id !== "rex");
  const faltan = lista.filter(n => n.ok === false);
  t.hidden = !faltan.length;
  $("#listaNecesitas").innerHTML = faltan.map(filaNecesidad).join("");
  accionesNecesidad($("#listaNecesitas"), lista, tarjetaNecesitas);
}
$("#btnNecesitasCerrar")?.addEventListener("click", () => { localStorage.setItem("rex.necesitas.oculto", "1"); $("#tarjetaNecesitas").hidden = true; aviso("Lo ves otra vez con «¿Qué necesito?»"); });
$("#lnkNecesito")?.addEventListener("click", e => { e.preventDefault(); queNecesito(); });
$("#btnNecesito")?.addEventListener("click", queNecesito);

$("#btnVer").onclick = () => window.REX_VER.jugar();
$("#btnComprobar").onclick = () => window.REX_VER.comprobar();

/* ---------------- trucos en vivo (memoria) ---------------- */
let memJuego = "", misTrucos = [];
async function estadoMem() {
  let e; try { e = await invoke("mem_estado"); } catch { return; }
  $("#buscador").hidden = $("#guardadosMem").hidden = $("#btnSoltar").hidden = !e.conectado;
  $("#trElegir").hidden = e.conectado;
  $("#trJuego").textContent = e.conectado ? e.nombre : "Elige el juego abierto";
  if (e.conectado) $("#ahoraNombre").textContent = e.nombre.replace(/\.exe$/i, "");
  if (e.conectado && memJuego !== e.nombre) { memJuego = e.nombre; cargarTrucos(); }
  if (!e.conectado) cargarProcesos();
}
async function cargarProcesos() {
  try {
    const l = await invoke("mem_procesos");
    $("#procesos").innerHTML = l.map(p => `<option value="${p.pid}" data-n="${esc(p.nombre)}">${esc(p.nombre)} · ${p.ram_mb} MB</option>`).join("");
  } catch (e) { $("#procesos").innerHTML = `<option>${esc(e)}</option>`; }
}
$("#btnProcesos").onclick = cargarProcesos;
$("#btnAbrirProc").onclick = async () => {
  const o = $("#procesos").selectedOptions[0]; if (!o?.value) return;
  try { aviso(await invoke("mem_abrir", { pid: +o.value, nombre: o.dataset.n })); estadoMem(); } catch (e) { aviso(String(e), true); }
};
$("#btnSoltar").onclick = async () => { await invoke("mem_cerrar").catch(() => {}); memJuego = ""; estadoMem(); };

function msgT(t, c) { const m = $("#msgTrucos"); m.textContent = t; m.className = "msg " + (c || ""); }
function progresoMem(p) { const b = $("#memProg"); b.hidden = p <= 0 || p >= 1; b.style.setProperty("--p", p); }

$("#btnBuscar").onclick = async () => {
  const v = $("#valor").value; if (v === "") return msgT("Escribe el número que ves en el juego", "mal");
  msgT("Buscando…"); progresoMem(0.01);
  try { pintarRes(await invoke("mem_buscar", { valorBuscado: +v, tipoValor: $("#tipo").value }, { tiempo: 120000 })); }
  catch (e) { msgT(String(e), "mal"); } finally { progresoMem(1); }
};
async function filtrar(f) {
  const v = $("#valor").value;
  if (f === "exacto" && v === "") return msgT("Escribe el número nuevo", "mal");
  msgT("Filtrando…");
  try { pintarRes(await invoke("mem_siguiente", { filtro: f, valorBuscado: f === "exacto" ? +v : null }, { tiempo: 60000 })); }
  catch (e) { msgT(String(e), "mal"); }
}
$("#btnFiltrar").onclick = () => filtrar("exacto");
$$("[data-filtro]").forEach(b => (b.onclick = () => filtrar(b.dataset.filtro)));

function pintarRes(r) {
  msgT(r.total === 0 ? "No quedó nada. Busca de nuevo." : `${r.total.toLocaleString("es")} resultados`, r.total ? "ok" : "mal");
  const tipo = $("#tipo").value;
  $("#resultados").innerHTML = r.total > 400 ? '<p class="ayuda">Aún hay muchos: cambia el número en el juego y filtra otra vez.</p>' :
    r.muestra.map(([d, v]) => `<div class="res" data-d="${esc(d)}"><span><b>${esc(v)}</b><br><code>${esc(d)}</code></span>
      <input type="number" inputmode="decimal" value="${esc(v)}" aria-label="Nuevo valor">
      <span class="fila"><button class="b" data-a="poner">Poner</button><button class="b" data-a="congelar" title="Lo mantiene fijo">❄</button></span></div>`).join("");
  $$("#resultados .res button").forEach(b => (b.onclick = async () => {
    const f = b.closest(".res"), v = +f.querySelector("input").value, congelar = b.dataset.a === "congelar";
    try {
      aviso(await invoke("mem_poner", { dir: f.dataset.d, valorNuevo: v, tipoValor: tipo, congelar }));
      if (navigator.vibrate) navigator.vibrate(20);
      const nombre = prompt("¿Guardar este truco con un nombre? (Ej: Oro)");
      if (nombre) { misTrucos.push({ nombre, tipo, valor: v, congelar }); await invoke("mem_trucos_guardar", { juego: memJuego, trucos: misTrucos }); pintarTrucos(); }
    } catch (e) { aviso(String(e), true); }
  }));
}
async function cargarTrucos() { misTrucos = await invoke("mem_trucos", { juego: memJuego }).catch(() => []); pintarTrucos(); }
function pintarTrucos() {
  $("#listaTrucos").innerHTML = misTrucos.length ? misTrucos.map((t, i) => `<div class="res"><span>${esc(t.nombre)}</span><span>${esc(t.valor)}${t.congelar ? " ❄" : ""}</span>
    <button class="b" data-i="${i}" title="Prepara la búsqueda">Usar</button></div>`).join("")
    : '<p class="ayuda">Cuando pongas un valor, REX te ofrece guardarlo con un nombre.</p>';
  $$("#listaTrucos button").forEach(b => (b.onclick = () => {
    const t = misTrucos[+b.dataset.i]; $("#tipo").value = t.tipo; $("#valor").focus();
    msgT(`Busca el valor actual de «${t.nombre}» y luego ponle ${t.valor}.`);
  }));
}

/* ---------------- partidas (editor de guardados) ---------------- */
let gJ = null, gTipo = "", gArchivo = "", gOrig = null;
// Los juegos del teléfono (j.local) se editan aquí mismo, sin PC: mismos comandos con otro nombre.
const editar = (c, a) => gJ.local ? TAURI.core.invoke("trucos_" + c, { id: gJ.id, ...a }) : invoke("cheats_" + c, { id: gJ.id, carpeta: gJ.carpeta, ...a });
async function abrirPartidas(j) {
  gJ = j; $("#gJuego").textContent = j.nombre; $("#gEditor").innerHTML = ""; $("#gPie").hidden = true;
  try {
    const l = await editar("listar"); if (gJ !== j) return;
    gTipo = l.tipo;
    const s = $("#gPartidas"); s.hidden = !l.guardados.length;
    s.innerHTML = l.guardados.map(g => `<option value="${esc(g.archivo)}">${esc(g.titulo || g.archivo)} · ${new Date(g.fecha * 1000).toLocaleString("es")}</option>`).join("");
    if (!l.guardados.length) $("#gEditor").innerHTML = '<p class="ayuda">Este juego no tiene partidas guardadas.</p>';
    else leerPartida(s.value);
  } catch (e) { if (gJ === j) $("#gEditor").innerHTML = `<p class="msg mal">${esc(e)}</p>`; }
}
$("#gPartidas").onchange = e => leerPartida(e.target.value);

const campoHTML = (clave, nombre, valor, min, max, entero) => {
  const rango = max > min && max - min <= 1e7;
  return `<div class="campo" data-k="${esc(clave)}"><span>${esc(nombre)}</span>
    <input type="number" inputmode="decimal" value="${valor}" step="${entero ? 1 : "any"}" min="${min}" max="${max}">
    ${rango ? `<input type="range" value="${valor}" min="${min}" max="${max}" step="${entero ? 1 : (max - min) / 100}" aria-label="${esc(nombre)}">` : ""}</div>`;
};

async function leerPartida(archivo) {
  const j = gJ; gArchivo = archivo; $("#gPie").hidden = true; $("#gEditor").innerHTML = '<p class="ayuda">Leyendo…</p>';
  const otra = () => gJ !== j || gArchivo !== archivo; // ya se eligió otro juego u otra partida
  try {
    if (gTipo === "ficha") {
      const f = await editar("ficha", { archivo }); if (otra()) return;
      gOrig = f;
      // Un RPG puede traer miles de datos: cada sección se pinta al abrirla, de 200 en 200.
      $("#gEditor").innerHTML = f.secciones.map((s, i) => `<details class="tarjeta" data-s="${i}"${i ? "" : " open"}><summary><small>${esc(s.titulo)} (${s.campos.length})</small></summary>
        ${s.explica ? `<p class="ayuda">${esc(s.explica)}</p>` : ""}<div></div></details>`).join("");
      $$("#gEditor details").forEach(d => {
        const campos = f.secciones[+d.dataset.s].campos, caja = d.querySelector("div"), b = document.createElement("button");
        let n = 0;
        b.textContent = "Ver más"; d.append(b);
        b.onclick = () => {
          caja.insertAdjacentHTML("beforeend", campos.slice(n, n + 200).map(c => campoHTML(c.clave, c.nombre, c.valor, c.min, c.max, c.entero)).join(""));
          n += 200; b.hidden = n >= campos.length;
        };
        if (d.open) b.click(); else d.addEventListener("toggle", () => { if (d.open && !n) b.click(); });
      });
    } else {
      const e = await editar("leer", { archivo }); if (otra()) return;
      gOrig = e;
      const rel = new Set(e.relaciones);
      $("#gEditor").innerHTML =
        `<div class="tarjeta"><small>Dinero</small>${campoHTML("oro", "Oro", e.oro, 0, 99999999, true)}</div>` +
        `<div class="tarjeta"><small>Personajes</small>${e.personajes.map(p =>
          campoHTML(`p:${p.indice}:nivel`, `${p.nombre} · nivel`, p.nivel, 1, 99, true) +
          campoHTML(`p:${p.indice}:hp`, `${p.nombre} · vida`, p.hp, 0, 9999, true) +
          campoHTML(`p:${p.indice}:mp`, `${p.nombre} · magia`, p.mp, 0, 9999, true)).join("")}</div>` +
        (rel.size ? `<div class="tarjeta"><small>Relaciones</small>${e.variables.filter(v => rel.has(v.id)).map(v => campoHTML(`v:${v.id}`, v.nombre || "Variable " + v.id, +v.valor || 0, 0, 100, true)).join("")}</div>` : "") +
        `<div class="tarjeta"><small>Objetos</small>${e.objetos.filter(o => o.nombre).slice(0, 200).map(o => campoHTML(`o:${o.tipo}:${o.id}`, o.nombre, o.cantidad, 0, 99, true)).join("")}</div>`;
    }
    $("#gPie").hidden = false;
  } catch (e) { if (!otra()) $("#gEditor").innerHTML = `<p class="msg mal">${esc(e)}</p>`; }
}

// número ⇄ deslizador, y marca de "cambiado"
$("#gEditor").addEventListener("input", e => {
  const c = e.target.closest(".campo"); if (!c) return;
  c.querySelectorAll("input").forEach(i => i !== e.target && (i.value = e.target.value));
  c.classList.add("cambiado");
});

$("#gGuardar").onclick = async () => {
  const cambiados = $$("#gEditor .campo.cambiado").map(c => [c.dataset.k, +c.querySelector("input").value]);
  if (!cambiados.length) return aviso("No cambiaste nada");
  // Una casilla vacía se guardaba como 0.
  const vacia = $$("#gEditor .campo.cambiado").find(c => c.querySelector("input").value.trim() === "");
  if (vacia) { vacia.querySelector("input").focus(); return aviso(`Escribe un número en «${vacia.querySelector("span").textContent}»`, true); }
  try {
    let r;
    if (gTipo === "ficha") r = await editar("ficha_guardar", { archivo: gArchivo, cambios: Object.fromEntries(cambiados) });
    else {
      const c = { oro: null, objetos: [], personajes: [], variables: [], interruptores: [] };
      const pers = {};
      for (const [k, v] of cambiados) {
        const p = k.split(":");
        if (k === "oro") c.oro = v;
        else if (p[0] === "p") { const o = gOrig.personajes.find(x => x.indice == p[1]); pers[p[1]] = pers[p[1]] ?? { ...o, habilidades: null }; pers[p[1]][p[2]] = v; }
        else if (p[0] === "v") c.variables.push({ id: +p[1], valor: v });
        else if (p[0] === "o") c.objetos.push({ tipo: p[1], id: +p[2], cantidad: v });
      }
      c.personajes = Object.values(pers);
      r = await editar("guardar", { archivo: gArchivo, cambios: c });
    }
    aviso("✓ Guardado. Copia: " + r.copia);
    leerPartida(gArchivo);
  } catch (e) { aviso(String(e), true); }
};
$("#gDeshacer").onclick = async () => {
  try { aviso(await editar("deshacer", { archivo: gArchivo })); leerPartida(gArchivo); } catch (e) { aviso(String(e), true); }
};

/* ---------------- traducción en vivo ---------------- */
function pintarTraduccion(p) {
  const pct = p.total ? p.hechas / p.total : 0;
  $("#tProg").style.setProperty("--p", pct);
  $("#tEstado").textContent = p.terminado ? "Traducción terminada" : `Traduciendo… ${Math.floor(pct * 100)} %`;
  const min = p.segundos_restantes != null ? ` · faltan ~${Math.ceil(p.segundos_restantes / 60)} min` : "";
  $("#tDetalle").textContent = `${p.hechas.toLocaleString("es")} de ${p.total.toLocaleString("es")} frases${min}${p.fallidas ? ` · ${p.fallidas} fallidas` : ""}. ${p.mensaje || ""}`;
  $("#tPausa").disabled = $("#tCancelar").disabled = !!p.terminado;
  if (p.terminado && tPausa) { tPausa = false; $("#tPausa").textContent = "⏸ Pausar"; }
  if (p.muestras?.length) $("#tMuestras").innerHTML = p.muestras.slice(-5).map(([o, t]) => `<div class="res" style="grid-template-columns:1fr"><code>${esc(o)}</code><span>${esc(t)}</span></div>`).join("");
}
let tPausa = false;
$("#tPausa").onclick = async () => {
  try { await invoke("traduccion_pausar", { pausa: !tPausa }); } catch (e) { return aviso(String(e), true); }
  tPausa = !tPausa; $("#tPausa").textContent = tPausa ? "▶ Seguir" : "⏸ Pausar"; };
$("#tCancelar").onclick = async () => { if (await confirm("¿Cancelar la traducción?")) invoke("traduccion_cancelar").catch(e => aviso(String(e), true)); };

/* ---------------- monitor ---------------- */
// El PC solo mide mientras alguien mira (ahorra CPU en el PC y batería aquí).
let monVisto = null;
function monitor(si) { if (si !== monVisto && PC) { monVisto = si; invoke("monitor_visible", { si }).catch(() => {}); } }
function pintarMonitor(s) {
  const pct = v => (v == null ? "–" : Math.round(v) + "%");
  $("#mCpu").textContent = pct(s.cpu); $("#mRam").textContent = pct(s.ram);
  $("#mGpu").textContent = pct(s.gpu); $("#mTemp").textContent = s.temp == null ? "–" : Math.round(s.temp) + "°";
}

/* ---------------- control de TV (flechas del mando) ---------------- */
const esTele = matchMedia("(pointer: none)").matches || /\bTV\b|AFT|BRAVIA|GoogleTV/i.test(navigator.userAgent);
if (esTele) document.body.classList.add("tele");
document.addEventListener("keydown", e => {
  const dir = { ArrowUp: [0, -1], ArrowDown: [0, 1], ArrowLeft: [-1, 0], ArrowRight: [1, 0] }[e.key];
  if (!dir || /INPUT|SELECT|TEXTAREA/.test(document.activeElement?.tagName) && dir[0]) return;
  const vis = el => el.offsetParent !== null && !el.closest("[hidden],.vista:not(.activa)");
  // Con la ventana de envío abierta las flechas no se van a lo que está detrás.
  const tapa = !$("dialog[open]") && $("#pase.grande:not([hidden])");
  const todos = $$("button,input,select,[tabindex]").filter(el => !el.disabled && (tapa ? tapa.contains(el) : vis(el)));
  const a = document.activeElement?.getBoundingClientRect?.();
  if (!a || document.activeElement === document.body) return todos[0]?.focus();
  const cx = a.left + a.width / 2, cy = a.top + a.height / 2;
  let mejor = null, md = Infinity;
  for (const el of todos) {
    if (el === document.activeElement) continue;
    const r = el.getBoundingClientRect(), x = r.left + r.width / 2 - cx, y = r.top + r.height / 2 - cy;
    const avance = x * dir[0] + y * dir[1]; if (avance <= 1) continue;
    const d = avance + Math.abs(x * dir[1] + y * dir[0]) * 2.5;
    if (d < md) { md = d; mejor = el; }
  }
  if (mejor) { e.preventDefault(); mejor.focus(); mejor.scrollIntoView({ block: "nearest", inline: "nearest", behavior: "smooth" }); }
});
/* ---------------- inicio ---------------- */
async function refrescar(aMano) { cargarJuegos(aMano); estadoMem(); }
// La app del celular abre siempre en «Teléfono», aunque ya esté unida al PC; al emparejar sí se va a «Jugar».
function entrar(v = "jugar") {
  $("#conectar").hidden = true; $("#app").hidden = false;
  $$("#pestanas button").forEach(b => (b.hidden = b.classList.contains("solo-apk") && !EN_APK));
  tarjetaPC();
  estadoPC(false); abrirEventos(); refrescar(); ir(v); tarjetaNecesitas();
  $("#pestanas button").focus();
}
if ("serviceWorker" in navigator && !EN_APK && location.protocol.startsWith("http")) navigator.serviceWorker.register("sw.js").catch(() => {});
window.REX = { ocupado: () => ordenes > 0, $, $$, esc, ir, aviso, hoja, invoke, queNecesito, EN_APK, TAURI, entrarLocal, mostrarConectar, abrirPartidas, pedir, reencontrarPC, abrirMoonlight, desconectarPC, jugarConMando, estadoPC, EN_IOS, pc: () => PC, hayPC: () => !!PC?.llave };
if (EN_APK) {
  // Android deja la app viva por detrás: si vuelves un buen rato después, también empieza en «Teléfono».
  let oculta = 0;
  document.addEventListener("visibilitychange", () => {
    if (document.hidden) { oculta = Date.now(); return; }
    const v = $(".vista.activa")?.dataset.vista;
    if (oculta && Date.now() - oculta > 6e5 && (v === "jugar" || v === "biblioteca") && !$("#app").hidden && !$("dialog[open]")) ir("telefono");
  });
}
if (PC?.llave) entrar(EN_APK ? "telefono" : "jugar"); else if (EN_APK) entrarLocal(); else mostrarConectar();
