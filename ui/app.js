// REX · Copyright (C) 2026 CAZU · Licencia GPL-3.0-or-later (ver LICENSE).
// REX · interfaz. Habla con el núcleo Rust mediante invoke().
// Si abres index.html en un navegador normal (sin Tauri), funciona en modo demostración.
"use strict";
const $ = (s, r = document) => r.querySelector(s), $$ = (s, r = document) => [...r.querySelectorAll(s)];
const TAURI = window.__TAURI__;
const invoke = (cmd, args) => TAURI ? (window.rexInvoke || TAURI.core.invoke)(cmd, args) : Promise.reject("Modo demostración: abre REX con «npm run dev».");
const NOMBRE_TEMA = { neon: "Neón", pop: "Pop", suave: "Suave" };
const esc = s => String(s ?? "").replace(/[&<>"']/g, c => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" })[c]);

/* ---------- preferencias (se guardan solas) ---------- */
const PREF = Object.assign({ tema: "neon", escena: "estilo", anim: true, fondo: true }, JSON.parse(localStorage.getItem("rex-pref") || "{}"));
const guardarPref = () => localStorage.setItem("rex-pref", JSON.stringify(PREF));

/* ---------- avisos ---------- */
function aviso(texto, color) {
  const a = document.createElement("div");
  a.className = "aviso"; a.textContent = texto;
  if (color) a.style.borderLeftColor = color;
  $("#avisos").append(a);
  setTimeout(() => { a.classList.add("sale"); setTimeout(() => a.remove(), 300); }, (+window.RexAjustes?.v?.["not.duracion"] || 3.2) * 1000);
}

/* ---------- navegación ---------- */
function moverIndicador() {
  const act = $(".nav-item.activo");
  if (act) $(".nav-indicador").style.transform = `translateY(${act.offsetTop}px)`;
}
function ir(pag) {
  pag = window.RexLateral?.destino(pag) ?? pag;
  $$(".nav-item").forEach(b => b.classList.toggle("activo", b.dataset.pag === pag));
  $$(".pagina").forEach(p => p.classList.toggle("visible", p.id === "pag-" + pag));
  window.RexLateral?.alCambiar(pag);
  moverIndicador();
  requestAnimationFrame(moverSegmento);
}
$$(".nav-item").forEach(b => b.onclick = () => ir(b.dataset.pag));
$$("[data-ir]").forEach(b => b.onclick = () => ir(b.dataset.ir));

/* ---------- temas e interruptores ---------- */
function aplicarPref() {
  document.body.dataset.theme = PREF.tema;
  document.body.classList.toggle("sin-anim", !PREF.anim);
  $("#fondo").style.display = PREF.fondo ? "" : "none";
  $$(".tema[data-tema]").forEach(t => t.classList.toggle("activo", t.dataset.tema === PREF.tema));
  $$(".tema[data-escena]").forEach(t => t.classList.toggle("activo", t.dataset.escena === PREF.escena));
  document.body.classList.toggle("escena", PREF.escena !== "estilo");
  $$("[data-pref]").forEach(s => { s.classList.toggle("on", !!PREF[s.dataset.pref]); s.setAttribute("aria-checked", String(!!PREF[s.dataset.pref])); });
  if (!window.pintarPildora?.()) $("#pildoraTema").textContent = "Tema: " + NOMBRE_TEMA[PREF.tema];
  requestAnimationFrame(() => { moverIndicador(); moverSegmento(); });
}
function tema(nombre) { PREF.tema = nombre; guardarPref(); aplicarPref(); }
$$(".tema[data-tema]").forEach(t => t.onclick = () => { tema(t.dataset.tema); aviso("Estilo " + NOMBRE_TEMA[t.dataset.tema] + " aplicado"); });
const NOMBRE_ESCENA = { estilo: "el del estilo", ojo: "Ojo de luz", agujero: "Agujero negro" };
function escena(nombre) { PREF.escena = nombre; guardarPref(); aplicarPref(); }
$$(".tema[data-escena]").forEach(t => t.onclick = () => { escena(t.dataset.escena); aviso("Fondo: " + NOMBRE_ESCENA[t.dataset.escena]); });
$$("[data-pref]").forEach(s => s.onclick = () => { PREF[s.dataset.pref] = !PREF[s.dataset.pref]; guardarPref(); aplicarPref(); });

/* ---------- Ollama (real) ---------- */
async function comprobarOllama() {
  const caja = $("#tarjetaOllama"), pie = $("#pieOllama");
  caja.innerHTML = '<div class="esqueleto" style="width:60%"></div><div class="esqueleto"></div>';
  let e;
  try { e = await invoke("estado_ollama"); }
  catch (err) { e = { conectado: false, error: String(err) }; }
  OLLAMA = e; setTimeout(() => window.RexGuia?.ollama());
  if (!e.conectado) {
    pie.innerHTML = '<span class="punto rojo"></span>Ollama no conectado';
    caja.innerHTML = `<p class="ayuda">${esc(e.error || "Sin respuesta")}</p><p class="ayuda" style="margin-top:8px">Mientras tanto puedes traducir con Gemini, Groq o Azure.</p>`;
    return;
  }
  OLLAMA_MODELOS = e.modelos || []; if (prov === "ollama") elegirProv("ollama");
  const gpu = e.gpu_pct == null ? "" : ` · GPU ${e.gpu_pct} %`;
  pie.innerHTML = `<span class="punto"></span>Ollama conectado<br><span style="opacity:.75">${esc(e.cargado || "sin modelo cargado")}${gpu}</span>`;
  const aviso_gpu = e.gpu_pct != null && e.gpu_pct < 90
    ? `<p class="ayuda" style="color:var(--warn);margin-top:8px">⚠ Solo el ${e.gpu_pct} % del modelo está en la GPU: irá más lento. Prueba un modelo más pequeño.</p>` : "";
  caja.innerHTML = `<p><span class="etiqueta e-ok">conectado</span> versión ${esc(e.version || "?")}</p>
    <p class="ayuda" style="margin-top:10px">Modelos instalados (${e.modelos.length}):</p>
    <div class="chips">${e.modelos.map(m => `<span class="chip ${m === e.cargado ? "on" : ""}">${esc(m)}</span>`).join("") || '<span class="ayuda">ninguno · usa «ollama pull qwen3.5:4b»</span>'}</div>${aviso_gpu}`;
}
$("#refrescarOllama").onclick = comprobarOllama;

/* ---------- detector de motores (real) ---------- */
const QUE_HACER = {
  "RPG Maker MZ": "Traducción de textos JSON y edición de guardados.", "RPG Maker MV": "Traducción de textos JSON y edición de guardados.",
  "AliceSoft": "Traducción integrada (Evenicle y su saga, Rance…), con acentos en la letra del juego.", "Unity": "Editor de guardados si el juego está soportado (ej. Price for Freedom).",
  "Unity (IL2CPP)": "Editor de guardados si el juego está soportado (ej. Price for Freedom).", "Unity (Mono)": "Traducción en vivo con XUnity.AutoTranslator, y editor de guardados si el juego está soportado.",
  "Godot": "Traducción de menús y diálogos sin tocar el archivo del juego (Godot 3 y 4), y trucos en partidas.",
  "KiriKiri": "Novela visual: traducción de los guiones .ks de los .xp3 (va en un patchN.xp3 aparte; los cifrados aún no).",
  "Siglus": "Novela visual: traducción con msg-tool.", "Artemis": "Novela visual: traducción con msg-tool.",
  "BGI / Ethornell": "Novela visual: traducción con msg-tool.", "CatSystem2": "Novela visual: traducción con msg-tool.",
  "NScripter": "Novela visual: traducción del script nscript.", "Yu-Ris": "Novela visual: traducción con msg-tool.",
  "QLIE": "Novela visual: traducción con msg-tool.",
  "Ren'Py": "Novela visual: traducción de diálogos, menús, botones y nombres sin tocar el original, y editor de guardados.", "TyranoScript": "Novela visual: traducción de los guiones .ks (carpeta, package.nw o app.asar).", "Wolf RPG": "Traducción de mapas, eventos y base de datos (también 3.5), y guardados con RPG Save Editor.",
};
async function analizar(carpeta) {
  const r = $("#resMotores");
  r.innerHTML = `<h2>Analizando…</h2><p class="ruta">${esc(carpeta)}</p>` + '<div class="esqueleto" style="width:70%"></div><div class="esqueleto"></div><div class="esqueleto" style="width:55%"></div>';
  let d;
  try { d = await invoke("detectar_motor", { carpeta }); }
  catch (err) { r.innerHTML = `<h2>No se pudo analizar</h2><p class="ayuda">${esc(err)}</p>`; aviso("No se pudo analizar la carpeta", "var(--bad)"); return; }
  const nombreJuego = carpeta.split(/[\\/]/).filter(Boolean).pop();
  if (!d.resultados.length) {
    r.innerHTML = `<h2>Motor desconocido</h2><p class="ruta">${esc(carpeta)}</p><p class="ayuda">Revisé ${d.archivos_revisados} archivos y no reconocí el motor. ¿Elegiste la carpeta donde está el .exe del juego?</p>`;
    aviso("No reconocí el motor", "var(--warn)");
    return;
  }
  const max = Math.max(...d.resultados.map(x => x.puntos), 3);
  r.innerHTML = `<h2>Resultado</h2><p class="ruta">${esc(carpeta)}</p>` + d.resultados.map((x, i) => `
    <div class="resultado" style="animation-delay:${i * .08}s"><div class="ico">${esc(x.sigla)}</div>
      <div class="info">${esc(x.motor)} <span class="etiqueta ${x.certeza === "casi seguro" ? "e-ok" : "e-warn"}">${esc(x.certeza)}</span>${x.soporte === false ? ' <span class="etiqueta e-warn">REX lo reconoce, aún no lo traduce</span>' : ""}
        <small>${x.pruebas.map(esc).join(" · ")}</small>${i === 0 && QUE_HACER[x.motor] ? `<small style="margin-top:4px">👉 ${QUE_HACER[x.motor]}</small>` : ""}</div>
      <div class="confianza"><div class="barra quieta"><i data-w="${Math.min(100, x.puntos / max * 100)}"></i></div></div></div>`).join("")
    + (d.recortado ? '<p class="ayuda" style="margin-top:10px">La carpeta es enorme: revisé solo los primeros 20 000 archivos.</p>' : "")
    + '<div class="botones" style="margin-top:16px"><button class="boton" id="motAgregar">➕ Agregar a la biblioteca</button><button class="boton sec" data-ir2="traducir">Traducir</button><button class="boton sec" data-ir2="guardados">Cheats</button><button class="boton sec" id="motReglas" title="Baja la lista de motores más nueva (SteamDB)">🔄 Actualizar lista de motores</button></div>'
    + (d.antitrampas?.length ? `<p class="ayuda" style="margin-top:10px">🛡️ Trae antitrampas: ${d.antitrampas.map(esc).join(", ")}. No uses cheats de memoria en partidas en línea.</p>` : "");
  $("#motAgregar").onclick = async () => {
    try { const j = await invoke("biblioteca_agregar", { carpeta }); aviso(`«${j.nombre}» agregado a tu biblioteca`); await cargarBiblioteca(); ir("biblioteca"); }
    catch (e) { aviso(String(e), "var(--warn)"); }
  };
  $("#motReglas").onclick = async () => {
    try { aviso(await invoke("motores_actualizar_reglas")); analizar(carpeta); }
    catch (e) { aviso(String(e), "var(--warn)"); }
  };
  setTimeout(() => $$("#resMotores [data-w]").forEach(b => b.style.width = b.dataset.w + "%"), 60);
  $$("#resMotores [data-ir2]").forEach(b => b.onclick = () => b.dataset.ir2 === "traducir" ? traducirJuego(carpeta) : b.dataset.ir2 === "guardados" ? cheatsJuego(carpeta) : ir(b.dataset.ir2));
  const motor = d.resultados[0].motor;
  $("#pildoraJuego").textContent = $("#pildoraJuego").title = `🎮 ${nombreJuego} · ${motor}`;
  $("#heroeTitulo").textContent = nombreJuego;
  $("#heroeTexto").textContent = `${motor}. ${QUE_HACER[motor] || "Motor reconocido."}`;
  $("#heroePortada").textContent = nombreJuego.slice(0, 18);
  aviso("Motor detectado: " + motor);
}
$("#zona").onclick = async () => {
  if (!TAURI) return aviso("Modo demostración: abre REX con «npm run dev».", "var(--warn)");
  const carpeta = await TAURI.dialog.open({ directory: true, title: "Elige la carpeta del juego" });
  if (carpeta) analizar(carpeta);
};
// Un juego en .rar, .zip o .7z: se saca a su carpeta y se abre como cualquier otro.
let sacando = false;
async function abrirComprimido(ruta) {
  if (sacando) return aviso("Espera a que termine el juego anterior.", "var(--warn)");
  sacando = true;
  try {
    ir("motores");
    const carpeta = await RexComprimido.sacar(ruta);
    if (carpeta) await analizar(carpeta);
  } catch (e) {
    if (String(e) !== "ES_CONSOLA") return aviso(String(e), "var(--bad)");
    await RexComprimido.consola(ruta).catch(x => aviso(String(x), "var(--bad)"));
  } finally { sacando = false; }
}
$("#zonaRar").onclick = async () => {
  if (!TAURI) return aviso("Modo demostración: abre REX con «npm run dev».", "var(--warn)");
  const ruta = await TAURI.dialog.open({ title: "Elige el juego comprimido", filters: [{ name: "Juegos comprimidos", extensions: ["rar", "zip", "7z"] }] });
  if (ruta) abrirComprimido(ruta);
};
if (TAURI) {
  const zona = $("#zona"), ev = TAURI.event;
  ev.listen("tauri://drag-enter", () => zona.classList.add("encima"));
  ev.listen("tauri://drag-leave", () => zona.classList.remove("encima"));
  ev.listen("tauri://drag-drop", e => {
    zona.classList.remove("encima");
    if (e.payload.paths?.length && window.RexMods?.soltar(e.payload.paths)) return;
    const ruta = e.payload.paths && e.payload.paths[0];
    // Las partes de un mismo .rar sueltas a la vez cuentan como un solo juego.
    const suyo = r => r.replace(/(\.part\d+)?\.(rar|r\d\d)$/i, "").toLowerCase();
    if (ruta && window.RexComprimido?.es(ruta) && e.payload.paths.every(r => RexComprimido.es(r) && suyo(r) === suyo(ruta))) return abrirComprimido(ruta);
    if (e.payload.paths?.length > 1 && window.RexParaTi) return RexParaTi.soltar(e.payload.paths);
    if (ruta) { ir("motores"); analizar(ruta); }
  });
}

/* ---------- biblioteca y lanzador ---------- */
let JUEGOS = [], orden = "reciente", jugando = new Set(), abierto = null;
const DEGRADADOS = ["#6a4bd1,#e85aa8", "#0f9b8e,#5ad1e8", "#ff7a59,#ffc15e", "#3a7bd5,#00d2ff", "#c33764,#1d2671", "#11998e,#38ef7d"];
function tapa(j) {
  if (j.portada) return `background-image:url('${j.portada}')`;
  let h = 0; for (const c of j.nombre) h = (h * 31 + c.charCodeAt(0)) >>> 0;
  return `background:linear-gradient(150deg,${DEGRADADOS[h % DEGRADADOS.length]})`;
}
const iniciales = n => n.split(/\s+/).filter(Boolean).slice(0, 2).map(p => p[0]).join("").toUpperCase();
const tiempo = m => m < 1 ? "sin jugar" : m < 60 ? `${m} min jugados` : `${(m / 60).toFixed(1).replace(".", ",")} h jugadas`;
async function cargarBiblioteca() {
  // Mientras se lee el disco, los juegos de la última vez (sin portadas pegadas: pesan demasiado).
  const cache = !JUEGOS.length && TAURI && localStorage.getItem("rex.bib");
  if (cache) try { JUEGOS = JSON.parse(cache); pintarBiblioteca(); pintarInicio(); } catch (e) { JUEGOS = []; }
  try { JUEGOS = await invoke("biblioteca_listar"); } catch (e) { JUEGOS = []; if (TAURI) aviso(String(e), "var(--bad)"); }
  pintarBiblioteca(); pintarInicio();
  window.RexArte?.cargar();
  if (TAURI) try { localStorage.setItem("rex.bib", JSON.stringify(JUEGOS.map(j => /^data:/.test(j.portada || "") ? { ...j, portada: null } : j))); } catch (e) { localStorage.removeItem("rex.bib"); }
  setTimeout(achicarPortadas, 3000);
  setTimeout(revisarJuegos, 1500);
  setTimeout(() => window.RexCofre?.ofrecer(), 2500); // juegos que volvieron sin sus partidas
}
/* v0.38: reconocer el juego en su tienda (Steam, GOG, DLsite) y avisar si una
   actualización del juego borró la traducción. */
let PERDIDAS = {}, identificando = false, avisoPerdidas = false;
async function revisarJuegos() {
  if (!TAURI) return;
  try {
    PERDIDAS = Object.fromEntries((await invoke("traduccion_revisar", { carpetas: JUEGOS.map(j => j.carpeta) })).map(r => [r.carpeta, r]));
    const n = Object.keys(PERDIDAS).length;
    if (n && !avisoPerdidas) { avisoPerdidas = true; aviso(n === 1 ? "Un juego se actualizó y perdió su traducción. Ábrelo en Juegos para volver a ponerla." : `${n} juegos se actualizaron y perdieron su traducción. Ábrelos en la Biblioteca para volver a ponerla.`, "var(--warn)"); }
    if (n) pintarBiblioteca();
  } catch (e) {}
  if (identificando) return;
  identificando = true; let cambio = false;
  const dia = 86400;
  for (const j of [...JUEGOS]) {
    const f = j.ficha;
    if (f && (f.revisado > 0 || !f.tienda) && (f.tienda || Date.now() / 1000 - f.revisado < 30 * dia)) continue;
    try { Object.assign(j, await invoke("biblioteca_identificar", { id: j.id })); cambio = true; } catch (e) {}
  }
  identificando = false;
  if (cambio) { pintarBiblioteca(); pintarInicio(); }
  window.RexArte?.automatico(); // portada, fondo y logo que falten
}
async function reaplicarTraduccion(carpeta, boton) {
  if (boton) { boton.disabled = true; boton.textContent = "Poniendo la traducción…"; }
  try { aviso(await invoke("traduccion_reaplicar", { carpeta }), "var(--ok)"); delete PERDIDAS[carpeta]; pintarBiblioteca(); if (abierto) abrirDetalle(abierto); }
  catch (e) { aviso(String(e), "var(--bad)"); if (boton) { boton.disabled = false; boton.textContent = "↻ Volver a poner la traducción"; } }
}
/* Las portadas automáticas se guardaban enteras (hasta 3 MB cada una dentro de biblioteca.json):
   se achican una vez a ~150 KB, así la biblioteca carga y se pinta mucho más rápido. */
let achicando = false;
async function achicarPortadas() {
  if (!TAURI || achicando || !window.RexPortadas?.mini) return;
  achicando = true; let cambio = false;
  for (const j of JUEGOS) {
    if (!j.portada || j.portada.length < 400000) continue;
    try {
      const p = await RexPortadas.mini(j.portada);
      if (p && p.length < j.portada.length / 2) { Object.assign(j, await invoke("biblioteca_editar", { id: j.id, portada: p, miniatura: true })); cambio = true; }
    } catch (e) {}
  }
  achicando = false;
  if (cambio) { pintarBiblioteca(); pintarInicio(); }
}
function pintarBiblioteca() {
  llenarJuegosTr(); llenarJuegosCh();
  const q = $("#bibBuscar").value.toLowerCase();
  pintarMotores();
  const lista = JUEGOS.filter(j => (j.nombre + " " + (j.motor || "")).toLowerCase().includes(q) && (!motorFiltro || (j.motor || "Motor desconocido") === motorFiltro)).sort((a, b) =>
    (b.favorito - a.favorito) || (orden === "nombre" ? a.nombre.localeCompare(b.nombre) : orden === "motor" ? (a.motor || "~").localeCompare(b.motor || "~") || a.nombre.localeCompare(b.nombre) :
      orden === "tiempo" ? b.minutos_jugados - a.minutos_jugados : (b.ultima_vez || b.agregado) - (a.ultima_vez || a.agregado)));
  $("#numJuegos").hidden = !JUEGOS.length; $("#numJuegos").textContent = JUEGOS.length;
  $("#bibVacia").hidden = JUEGOS.length > 0;
  $("#juegos").innerHTML = lista.map((j, i) => `
    <div class="juego ${jugando.has(j.id) ? "jugando" : ""}" data-id="${j.id}" tabindex="0" role="button" aria-label="${esc(j.nombre)}" style="animation-delay:${Math.min(i, 12) * .04}s">
      <div class="tapa" style="${tapa(j)}">${j.portada ? "" : window.RexArte?.tarjeta(j) ?? esc(iniciales(j.nombre))}</div>
      <span class="insignia">${jugando.has(j.id) ? "● Jugando" : esc(j.motor || "Motor desconocido")}</span>
      ${PERDIDAS[j.carpeta] && !jugando.has(j.id) ? '<span class="insignia perdida" title="Una actualización del juego quitó la traducción">⚠ Sin traducción</span>' : ""}
      ${j.favorito ? '<span class="fav">★</span>' : ""}
      <div class="pie"><b>${esc(j.nombre)}</b><small>${tiempo(j.minutos_jugados)}</small></div>
      <button class="jugar-rapido" data-jugar="${j.id}" title="Jugar">▶</button>
    </div>`).join("");
  $$("#juegos .juego").forEach(c => c.onclick = e => {
    if (e.target.dataset.jugar) { e.stopPropagation(); return jugar(e.target.dataset.jugar); }
    abrirDetalle(c.dataset.id);
  });
  $$("#juegos .juego").forEach(c => c.onkeydown = e => { if (e.target === c && (e.key === "Enter" || e.key === " ")) { e.preventDefault(); abrirDetalle(c.dataset.id); } });
}
// Filtro por motor (mejorador v0.36): una pastilla por motor que haya en la biblioteca.
let motorFiltro = "";
function pintarMotores() {
  const cont = $("#bibMotores"); if (!cont) return;
  const cuenta = {}; JUEGOS.forEach(j => { const m = j.motor || "Motor desconocido"; cuenta[m] = (cuenta[m] || 0) + 1; });
  const ms = Object.keys(cuenta).sort();
  if (motorFiltro && !cuenta[motorFiltro]) motorFiltro = "";
  cont.hidden = ms.length < 2;
  cont.innerHTML = [["", "Todos", JUEGOS.length], ...ms.map(m => [m, m, cuenta[m]])].map(([v, t, n]) =>
    `<button class="chip ${v === motorFiltro ? "on" : ""}" data-motor="${esc(v)}">${esc(t)} <small>${n}</small></button>`).join("");
  cont.querySelectorAll("[data-motor]").forEach(b => b.onclick = () => { motorFiltro = b.dataset.motor; pintarBiblioteca(); });
}
function pintarInicio() {
  const ult = [...JUEGOS].sort((a, b) => (b.ultima_vez || b.agregado) - (a.ultima_vez || a.agregado))[0];
  if (!ult) return;
  $("#heroeTitulo").textContent = ult.nombre;
  $("#heroeTexto").textContent = `${ult.motor || "Juego"} · ${tiempo(ult.minutos_jugados)}. ${QUE_HACER[ult.motor] || ""}`;
  const p = $("#heroePortada"); p.textContent = ult.portada ? "" : iniciales(ult.nombre); p.style.cssText = tapa(ult) + ";background-size:cover;background-position:center";
  const b = $("#heroeJugar"); b.hidden = false; b.onclick = () => jugar(ult.id);
  window.RexArte?.inicio(ult);
}
function abrirDetalle(id) {
  const j = JUEGOS.find(x => x.id === id); if (!j) return;
  abierto = id;
  $("#detPortada").style.cssText = tapa(j); $("#detPortada").textContent = j.portada ? "" : iniciales(j.nombre);
  $("#detNombre").textContent = j.nombre; $("#detRuta").textContent = j.exe || j.carpeta;
  $("#detChips").innerHTML = [j.motor || "Motor desconocido", tiempo(j.minutos_jugados), j.favorito ? "★ Favorito" : "☆ Marcar favorito"]
    .map((t, i) => `<span class="chip ${i === 2 ? "on" : ""}" ${i === 2 ? 'data-fav style="cursor:pointer"' : ""}>${esc(t)}</span>`).join("");
  $("#detChips [data-fav]").onclick = () => editarJuego(id, { favorito: !j.favorito });
  const f = j.ficha, tiendas = { steam: "Steam", gog: "GOG", dlsite: "DLsite", rockstar: "Rockstar" };
  let extra = "";
  if (f?.tienda) extra += `<span class="chip" ${f.url ? 'data-tienda style="cursor:pointer"' : ""} title="Reconocido por su número en la tienda${f.url ? ". Clic: abrir su página" : ""}">🏷 ${tiendas[f.tienda] || f.tienda} ${esc(f.id)}</span>`;
  if (f?.espanol) extra += `<span class="chip on" title="La tienda dice que el juego ya viene en español: mira sus opciones antes de traducir">Español oficial</span>`;
  $("#detChips").insertAdjacentHTML("beforeend", extra);
  invoke("juego_version", { carpeta: j.carpeta }).then(v => {
    if (abierto !== id) return;
    const de = { juego: "Lo dice el propio juego", titulo: "Sale en el título del juego", carpeta: "Sale en el nombre de su carpeta", exe: "Sale en su .exe", steam: "Número de compilación de Steam: el juego no dice otra versión" };
    $("#detVersion")?.remove();
    $("#detChips").insertAdjacentHTML("beforeend", `<span class="chip" id="detVersion" title="${v ? de[v.de] : "Ni el juego ni su carpeta dicen qué versión es"}">${v ? "Versión " + esc(v.version) : "Versión desconocida"}</span>`);
  }, () => {});
  const bt = $("#detChips [data-tienda]"); if (bt) bt.onclick = () => invoke("biblioteca_tienda_abrir", { id }).catch(e => aviso(String(e), "var(--bad)"));
  $("#detReaplicar")?.remove();
  const perdida = PERDIDAS[j.carpeta];
  if (perdida) {
    $("#detChips").insertAdjacentHTML("afterend", `<div class="tarjeta" id="detReaplicar" style="margin-top:12px;padding:12px 14px;border-color:var(--warn)">
      <p class="ayuda" style="margin:0 0 8px">⚠ El juego se actualizó y ${perdida.cambiados === 1 ? "un archivo traducido fue reemplazado" : `${perdida.cambiados} archivos traducidos fueron reemplazados`}. REX puede volver a ponerla (${esc(perdida.origen)} → ${esc(perdida.destino)}): lo ya traducido sale de la memoria, gratis.</p>
      <button class="boton">↻ Volver a poner la traducción</button></div>`);
    $("#detReaplicar button").onclick = e => reaplicarTraduccion(j.carpeta, e.currentTarget);
  }
  $$("#detPerfiles button").forEach(b => { b.classList.toggle("activo", b.dataset.p === j.acelerador); b.onclick = () => editarJuego(id, { acelerador: b.dataset.p }); });
  $("#detJugar").disabled = jugando.has(id); $("#detJugar").textContent = jugando.has(id) ? "● Jugando…" : "▶ Jugar";
  $("#detDiario").hidden = true;
  $("#detalle").hidden = false;
  window.RexLateral?.abierto(j);
  window.RexArte?.cabecera(j);
}
const cerrarDetalle = () => { $("#detalle").hidden = true; abierto = null; };
$("#detCerrar").onclick = cerrarDetalle;
window.editarJuego = editarJuego;
async function editarJuego(id, cambios) {
  try {
    const j = await invoke("biblioteca_editar", { id, favorito: cambios.favorito ?? null, acelerador: cambios.acelerador ?? null, tecnologias: cambios.tecnologias ?? null, portada: cambios.portada ?? null, nombre: cambios.nombre ?? null });
    JUEGOS = JUEGOS.map(x => x.id === id ? j : x);
    // Acelerador y tecnologías no cambian la tarjeta: no hace falta repintar toda la biblioteca.
    if (cambios.favorito != null || cambios.portada != null || cambios.nombre != null) pintarBiblioteca();
    abrirDetalle(id);
  } catch (e) { aviso(String(e), "var(--bad)"); }
}
// CAZU v0.36: cerrar las demás apps (menos REX, el juego y los lanzadores). REX avisa, tú decides.
async function cerrarOtrasApps(intro, silencioso) {
  let apps = [];
  try { apps = (await invoke("apps_abiertas")) || []; } catch (e) { if (!silencioso) aviso(String(e), "var(--bad)"); return; }
  if (!apps.length) { if (!silencioso) aviso("No hay otras apps abiertas"); return; }
  const ventanas = apps.filter(a => !a.fondo), fondo = apps.filter(a => a.fondo);
  const lista = (ventanas.length ? "Apps abiertas:\n" + ventanas.map(a => "• " + a.nombre).join("\n") : "")
    + (fondo.length ? (ventanas.length ? "\n\n" : "") + "En segundo plano (Windows no las necesita):\n" + [...new Set(fondo.map(a => a.titulo || a.nombre))].map(n => "• " + n).join("\n") : "");
  if (!await confirm(`${intro}\n\n${lista}\n\nGuarda antes lo que estés haciendo: las apps con cambios sin guardar te preguntarán. REX, el juego, Windows, Steam y los otros lanzadores no se cierran.`)) return false;
  const r = await invoke("apps_cerrar", { pids: apps.flatMap(a => a.pids), forzar: false }).catch(e => (aviso(String(e), "var(--bad)"), null));
  if (!r) return true;
  if (r.cerradas.length) aviso("✓ Cerradas: " + r.cerradas.join(", "));
  if (r.siguen.length && await confirm(`Siguen abiertas: ${r.siguen.map(a => a.nombre).join(", ")}.\n\nPuede que te estén preguntando si guardar, o que se hayan ido a la bandeja.\n¿Forzar el cierre? Lo que no hayas guardado en ellas se pierde.`)) {
    const f = await invoke("apps_cerrar", { pids: r.siguen.flatMap(a => a.pids), forzar: true }).catch(e => (aviso(String(e), "var(--bad)"), null));
    if (f?.cerradas.length) aviso("✓ Forzadas: " + f.cerradas.join(", "));
    if (f?.siguen.length) aviso("No pude cerrar: " + f.siguen.map(a => a.nombre).join(", ") + " (en Extremo se cierran con permiso de administrador)", "var(--warn)");
  }
  return true;
}
window.cerrarOtrasApps = cerrarOtrasApps;
async function jugar(id) {
  const j = JUEGOS.find(x => x.id === id);
  // v0.36: si aceptas, el ayudante de administrador cierra también los de segundo plano de Windows.
  // v10 #1: lista con casillas (modulos/rex-cerrar.js); devuelve qué programas de fondo marcaste.
  // v0.39: Potencia máxima = Extremo + extras que el usuario marca (modulos/rex-potencia.js).
  const extremo = j?.acelerador === "extremo" || j?.acelerador === "potencia";
  const extras = j?.acelerador === "potencia" ? await window.elegirPotencia?.(id) : null;
  if (j?.acelerador === "potencia" && !extras) return; // canceló
  const elegido = extremo && !jugando.size ? await window.cerrarOtrasApps("Modo Extremo: marca lo que quieres cerrar para que la RAM y la potencia vayan al juego.", true, id) : null;
  const cerrarFondo = !!elegido;
  try {
    jugando.add(id); // antes de abrir: si el juego se cierra enseguida, el aviso de cierre no se pierde
    const diario = await invoke("juego_lanzar", { id, cerrarFondo, fondoElegidos: elegido?.fondo ?? null, forzar: elegido?.forzar ?? null, extras });
    pintarBiblioteca();
    aviso(`▶ ${j.nombre} abierto (${j.acelerador})`);
    window.REX_EVENTO?.("juego-abierto", { juego: j });
    if (abierto === id) { abrirDetalle(id); mostrarDiario(diario); }
  } catch (e) { jugando.delete(id); aviso(String(e), "var(--bad)"); }
}
function mostrarDiario(lineas) {
  const d = $("#detDiario"); d.hidden = false;
  d.innerHTML = lineas.map((l, i) => `<div style="animation-delay:${i * .08}s">✓ ${esc(l)}</div>`).join("");
}
$("#detJugar").onclick = () => abierto && jugar(abierto);
// Renombrar: el título de la ficha se vuelve editable; Enter guarda, Esc cancela.
$("#detRenombrar").onclick = () => {
  const h = $("#detNombre"), id = abierto, antes = h.textContent; if (!id) return;
  h.contentEditable = "true"; h.classList.add("editando"); h.focus(); getSelection().selectAllChildren(h);
  const fin = guardar => {
    h.contentEditable = "false"; h.classList.remove("editando"); h.onkeydown = h.onblur = null;
    const n = h.textContent.trim();
    if (guardar && n && n !== antes) editarJuego(id, { nombre: n }).then(() => JUEGOS.find(x => x.id === id)?.nombre === n && aviso("Nombre cambiado")); else h.textContent = antes;
  };
  h.onkeydown = e => { if (e.key === "Enter") { e.preventDefault(); fin(true); } if (e.key === "Escape") { e.preventDefault(); e.stopPropagation(); fin(false); } };
  h.onblur = () => fin(true);
};
$("#detCarpeta").onclick = () => {
  const j = JUEGOS.find(x => x.id === abierto); if (!j) return;
  const exe = j.exe && j.exe.startsWith(j.carpeta) ? j.exe.slice(j.carpeta.length).replace(/^[\\/]+/, "") : ".";
  invoke("seguridad_mostrar", { carpeta: j.carpeta, ruta: exe || "." }).catch(e => aviso(String(e), "var(--bad)"));
};
$("#detQuitar").onclick = async () => {
  const j = JUEGOS.find(x => x.id === abierto);
  if (!j || !await confirm(`¿Quitar «${j.nombre}» de la biblioteca? (No se borra ningún archivo del juego.)`)) return;
  try { await invoke("biblioteca_quitar", { id: j.id }); cerrarDetalle(); aviso("Quitado de la biblioteca"); cargarBiblioteca(); }
  catch (e) { aviso(String(e), "var(--bad)"); }
};
async function elegirCarpeta(titulo) {
  if (!TAURI) { aviso("Modo demostración: abre REX con «npm run dev».", "var(--warn)"); return null; }
  return TAURI.dialog.open({ directory: true, title: titulo });
}
$("#bibAgregar").onclick = async () => {
  const c = await elegirCarpeta("Elige la carpeta del juego"); if (!c) return;
  try { const j = await invoke("biblioteca_agregar", { carpeta: c }); aviso(`«${j.nombre}» agregado`); await cargarBiblioteca(); }
  catch (e) { aviso(String(e), "var(--warn)"); }
};
$("#bibEscanear").onclick = async () => {
  const c = await elegirCarpeta("Elige la carpeta donde guardas tus juegos"); if (!c) return;
  aviso("Buscando juegos…", "var(--accent)");
  try { const n = await invoke("biblioteca_escanear", { carpeta: c }); aviso(n.length ? `${n.length} juego(s) nuevo(s) en tu biblioteca` : "No encontré juegos nuevos ahí"); await cargarBiblioteca(); }
  catch (e) { aviso(String(e), "var(--bad)"); }
};
$("#bibBuscar").oninput = pintarBiblioteca;
$$("#bibOrden button").forEach(b => b.onclick = () => {
  orden = b.dataset.o; $$("#bibOrden button").forEach(x => x.classList.toggle("activo", x === b)); moverMarca($("#bibOrden")); pintarBiblioteca();
});
// Abierto desde el celular o Moonlight: la ventana también tiene que enterarse (modo juego).
// Si se abrió desde aquí, el id ya está en `jugando` y no hace nada.
if (TAURI) TAURI.event.listen("juego-abierto", e => {
  const id = e.payload?.id; if (!id || jugando.has(id)) return;
  jugando.add(id);
  pintarBiblioteca();
  if (abierto === id) { $("#detJugar").disabled = true; $("#detJugar").textContent = "● Jugando…"; }
  window.REX_EVENTO?.("juego-abierto", { juego: JUEGOS.find(x => x.id === id) || { id, nombre: e.payload.nombre } });
});
if (TAURI) TAURI.event.listen("juego-cerrado", e => {
  const { id, minutos, diario } = e.payload; jugando.delete(id);
  const j = JUEGOS.find(x => x.id === id);
  aviso(`${j ? j.nombre : "Juego"} cerrado · ${minutos} min. Todo volvió a la normalidad.`);
  if (abierto === id) mostrarDiario(diario);
  window.REX_EVENTO?.("juego-cerrado", { juego: j, minutos });
  cargarBiblioteca();
});

/* ---------- traducción (real) ---------- */
const PROV = {
  ollama: { tipo: "ollama", url: "http://127.0.0.1:11434", modelo: "qwen3.5:4b", lote: 12, clave: false,
    ayuda: "Local, gratis y privado. La velocidad depende de tu GPU." },
  gemini: { tipo: "openai", url: "https://generativelanguage.googleapis.com/v1beta/openai", modelo: "gemini-3.5-flash-lite", lote: 40, clave: true,
    ayuda: "Gratis con límites por minuto y por día. Clave en aistudio.google.com." },
  groq: { tipo: "openai", url: "https://api.groq.com/openai/v1", modelo: "openai/gpt-oss-20b", lote: 20, clave: true,
    ayuda: "Muy rápido, con límite de tokens por minuto. Clave en console.groq.com." },
  chatgpt: { tipo: "openai", url: "https://api.openai.com/v1", modelo: "gpt-5-mini", lote: 30, clave: true,
    ayuda: "ChatGPT de OpenAI: de pago por uso (sin plan gratis). Clave en platform.openai.com." },
  deepseek: { tipo: "openai", url: "https://api.deepseek.com/v1", modelo: "deepseek-chat", lote: 30, clave: true,
    ayuda: "IA china muy barata y buena en japonés y chino. De pago por uso. Clave en platform.deepseek.com." },
  azure: { tipo: "azure", url: "https://api.cognitive.microsofttranslator.com", modelo: "", lote: 50, clave: true,
    ayuda: "Traductor clásico sin IA generativa. 2 millones de caracteres gratis al mes." },
  mistral: { tipo: "mistral", url: "https://api.mistral.ai/v1", modelo: "mistral-small-latest", lote: 30, clave: true,
    ayuda: "IA europea con plan gratis de prueba (límites por minuto). Clave en console.mistral.ai." },
  cerebras: { tipo: "cerebras", url: "https://api.cerebras.ai/v1", modelo: "gpt-oss-120b", lote: 30, clave: true,
    ayuda: "Rapidísimo, con plan gratis por día. Clave en cloud.cerebras.ai." },
  openrouter: { tipo: "openrouter", url: "https://openrouter.ai/api/v1", modelo: "openrouter/free", lote: 20, clave: true,
    ayuda: "Muchos modelos con una sola clave; «openrouter/free» elige uno gratis. Clave en openrouter.ai." },
  deepl: { tipo: "deepl", url: "", modelo: "", lote: 50, clave: true,
    ayuda: "Traductor clásico sin IA generativa. 500 000 caracteres gratis al mes. Clave en deepl.com/pro-api." },
  google: { tipo: "google", url: "", modelo: "", lote: 100, clave: true,
    ayuda: "Google Cloud Translation, sin IA generativa. 500 000 caracteres gratis al mes. Clave en console.cloud.google.com (API «Cloud Translation»)." },
  libre: { tipo: "libre", url: "http://127.0.0.1:5000", modelo: "http://127.0.0.1:5000", lote: 64, clave: false,
    ayuda: "LibreTranslate, código abierto y sin IA generativa. Gratis en tu PC («pip install libretranslate» y luego «libretranslate»), o pon la dirección de un servidor. La clave es opcional." },
  local: { tipo: "local", url: "", modelo: "", lote: 100, clave: false,
    ayuda: "Firefox Translations dentro de REX: gratis, sin internet y muy rápido. La primera vez baja el modelo del idioma (unos 30 a 60 MB). Traduce algo peor que una IA: úsalo para menús o borradores." },
};
let OLLAMA_MODELOS = [], OLLAMA = null, prov = "ollama", trCarpeta = "", trCorriendo = false, trPausa = false;
const CLAVES = {}; // solo en memoria: nunca se guardan en disco
const TR_PREF = Object.assign({ prov: "ollama", origen: "en", destino: "es", modelos: {}, lotes: {} }, JSON.parse(localStorage.getItem("rex-trad") || "{}"));
const guardarTrPref = () => localStorage.setItem("rex-trad", JSON.stringify(TR_PREF));
function moverMarca(caja) {
  const act = $(".activo", caja), m = $(".marca", caja);
  if (!act || !act.offsetWidth) return;
  m.style.width = act.offsetWidth + "px"; m.style.height = act.offsetHeight + "px"; m.style.transform = `translate(${act.offsetLeft - 4}px, ${act.offsetTop - 4}px)`;
}
function moverSegmento() { $$(".segmentos").forEach(moverMarca); }
function elegirProv(p) {
  prov = p; TR_PREF.prov = p; guardarTrPref(); window.RexLateral?.modo(p);
  const c = PROV[p];
  $$("#proveedores button").forEach(x => x.classList.toggle("activo", x.dataset.p === p)); moverSegmento();
  $("#ayudaProv").textContent = c.ayuda;
  $("#campoModelo").hidden = ["azure", "local", "deepl", "google"].includes(p); $("#campoClave").hidden = !c.clave && p !== "libre";
  $("#campoModelo span").textContent = p === "libre" ? "Dirección del servidor" : "Modelo"; $("#campoRegion").hidden = p !== "azure";
  $("#trModelo").value = TR_PREF.modelos[p] || (p === "ollama" && OLLAMA_MODELOS[0]) || c.modelo;
  $("#trModelos").innerHTML = (p === "ollama" ? [...OLLAMA_MODELOS, ...TRADUCTORES_LOCALES.filter(m => !OLLAMA_MODELOS.includes(m))] : [c.modelo]).map(m => `<option value="${esc(m)}">`).join("");
  $("#ayudaTraductores").hidden = $("#campoHibrido").hidden = p !== "ollama";
  $("#trClave").value = CLAVES[p] || "";
  $("#lote").value = TR_PREF.lotes[p] || c.lote; $("#loteVal").textContent = $("#lote").value;
  llenarRespaldo(); window.RexGuia?.pintar();
}
// v0.36: traductor de respaldo si el principal falla (clave mala, cuota agotada, sin conexión).
function cfgDe(p) {
  const c = PROV[p];
  const modelo = TR_PREF.modelos[p] || (p === "ollama" && OLLAMA_MODELOS[0]) || c.modelo;
  return { tipo: c.tipo, url: p === "libre" ? modelo : c.url, modelo, clave: CLAVES[p] || null,
    region: $("#trRegion").value.trim() || null, lote: TR_PREF.lotes[p] || c.lote };
}
function llenarRespaldo() {
  const s = $("#trRespaldo");
  s.innerHTML = '<option value="">Nadie (detenerse)</option>' + Object.keys(PROV).filter(p => p !== prov)
    .map(p => `<option value="${p}">${esc($(`#proveedores [data-p="${p}"]`)?.textContent || p)}</option>`).join("");
  s.value = TR_PREF.respaldo && TR_PREF.respaldo !== prov ? TR_PREF.respaldo : "";
}
$("#trRespaldo").onchange = e => { TR_PREF.respaldo = e.target.value; guardarTrPref(); };
function respaldoTr() {
  const r = $("#trRespaldo").value;
  if (!r) return null;
  if (PROV[r].clave && !CLAVES[r]) { aviso("El respaldo no tiene clave: elígelo arriba y pega su clave, o usa «Sin IA».", "var(--warn)"); return undefined; }
  return [cfgDe(r)];
}
$$("#proveedores button").forEach(b => b.onclick = e => { e.preventDefault(); elegirProv(b.dataset.p); });
$("#lote").oninput = e => { $("#loteVal").textContent = e.target.value; TR_PREF.lotes[prov] = +e.target.value; guardarTrPref(); };
$("#trModelo").onchange = e => { TR_PREF.modelos[prov] = e.target.value.trim(); guardarTrPref(); };
$("#trClave").oninput = e => CLAVES[prov] = e.target.value.trim();
$("#trOrigen").onchange = e => { TR_PREF.origen = e.target.value; guardarTrPref(); if (trCarpeta) analizarTraduccion(); };
$("#trDestino").onchange = e => { TR_PREF.destino = e.target.value; guardarTrPref(); if (trCarpeta) analizarTraduccion(); };
const idiomas = () => ({ origen: $("#trOrigen").value, destino: $("#trDestino").value });
// Modelos de Ollama hechos solo para traducir (REX les habla con su propio formato).
const TRADUCTORES_LOCALES = ["hf.co/tencent/Hy-MT3-1.8B-GGUF:Q4_K_M", "hf.co/tencent/Hy-MT3-7B-GGUF:Q4_K_M", "translategemma:4b", "translategemma:12b"];
$("#trNube").innerHTML += Object.keys(PROV).filter(k => k !== "ollama").map(k => `<option value="${k}">${esc($(`#proveedores [data-p="${k}"]`)?.textContent || k)}</option>`).join("");
$("#trNube").value = TR_PREF.nube || "";
$("#trNube").onchange = e => { TR_PREF.nube = e.target.value; guardarTrPref(); };
function configTr() {
  const c = PROV[prov];
  const modelo = $("#trModelo").value.trim() || c.modelo;
  const cfg = { tipo: c.tipo, url: prov === "libre" ? modelo : c.url, modelo, clave: CLAVES[prov] || null,
    region: $("#trRegion").value.trim() || null, lote: +$("#lote").value };
  const n = prov === "ollama" && $("#trNube").value;
  if (n && PROV[n]) cfg.nube = cfgDe(n);
  return cfg;
}
function faltaClave() {
  const n = prov === "ollama" && $("#trNube").value;
  if (n && PROV[n]?.clave && !CLAVES[n]) { aviso("Para el modo híbrido falta la clave de " + $("#trNube").selectedOptions[0].textContent + ": elígelo arriba, pega la clave y vuelve a Ollama", "var(--warn)"); return true; }
  if (PROV[prov].clave && !CLAVES[prov]) { aviso("Pega la clave de la API de " + $("#proveedores .activo").textContent, "var(--warn)"); $("#trClave").focus(); return true; }
  return false;
}
let trRecordado = false;
function llenarJuegosTr() {
  const sel = $("#trJuego"), v = sel.value;
  // Recordar el último juego que se tradujo (mejorador v0.36).
  if (!trRecordado && JUEGOS.length) { trRecordado = true; if (!trCarpeta && JUEGOS.some(j => j.carpeta === TR_PREF.ultimo)) { trCarpeta = TR_PREF.ultimo; setTimeout(analizarTraduccion); } }
  sel.innerHTML = '<option value="">Elige un juego…</option>' + JUEGOS.map(j => `<option value="${esc(j.carpeta)}">${esc(j.nombre)}${j.motor ? " · " + esc(j.motor) : ""}</option>`).join("")
    + (trCarpeta && !JUEGOS.some(j => j.carpeta === trCarpeta) ? `<option value="${esc(trCarpeta)}">${esc(trCarpeta.split(/[\\/]/).pop())}</option>` : "");
  sel.value = trCarpeta || v;
}
$("#trJuego").onchange = e => { trCarpeta = e.target.value; TR_PREF.ultimo = trCarpeta; guardarTrPref(); analizarTraduccion(); };
$("#trCarpeta").onclick = async () => { const c = await elegirCarpeta("Elige la carpeta del juego a traducir"); if (c) { trCarpeta = c; llenarJuegosTr(); analizarTraduccion(); } };
function traducirJuego(carpeta) {
  // A mitad de una traducción no se cambia de juego: el avance quedaría apuntado al que no es.
  if (trCorriendo) return trCarpeta === carpeta ? ir("traducir") : aviso("REX está traduciendo otro juego. Espera a que termine o cancélalo.", "var(--warn)");
  trCarpeta = carpeta; TR_PREF.ultimo = carpeta; guardarTrPref(); llenarJuegosTr(); ir("traducir"); analizarTraduccion();
}
let nAnalisis = 0; // solo vale el último: si cambias rápido de juego, el anterior no pisa la pantalla
async function analizarTraduccion(instalar) {
  const mio = ++nAnalisis, guia = a => window.RexGuia?.analisis(a);
  const info = $("#trInfo"); $("#btnAplicar").disabled = $("#btnDeshacer").disabled = true;
  if (!trCarpeta) { info.innerHTML = '<p class="ayuda">Elige un juego de tu biblioteca o una carpeta.</p>'; return guia({}); }
  guia({ cargando: true });
  info.innerHTML = '<div class="esqueleto" style="width:70%"></div>';
  try {
    const a = await invoke("traduccion_analizar", { carpeta: trCarpeta, ...idiomas(), instalar: instalar === true });
    if (mio !== nAnalisis) return;
    guia(a); if (mio !== nAnalisis) return;
    if (a.unity) return avisoUnity(a.unity, info);
    if (a.permiso) return avisoPermiso(a, info);
    const fichaTr = JUEGOS.find(j => j.carpeta === trCarpeta)?.ficha;
    const pct = a.unicas ? Math.floor(a.ya_traducidas / a.unicas * 100) : 0;
    info.innerHTML = `<div class="chips"><span class="chip on">${esc(a.motor || "RPG Maker")}</span><span class="chip">${a.lineas.toLocaleString("es")} líneas</span><span class="chip">${a.unicas.toLocaleString("es")} textos únicos</span><span class="chip">${pct} % ya en memoria</span></div>`
      + (a.partes?.length ? `<p class="ayuda" style="margin-top:6px">${a.partes.map(([n, c]) => `${n}: ${c.toLocaleString("es")}`).join(" · ")}</p>` : "")
      + (a.saltados?.length ? `<details class="ayuda" style="margin-top:6px"><summary>No pude leer ${a.saltados.length} archivo(s). Ver</summary>${a.saltados.map(esc).join(", ")}</details>` : "")
      + (a.motor === "Ren'Py" ? `<p class="ayuda" style="margin-top:8px">Diálogos, opciones, botones y nombres. Los textos de pantallas que falten se anotan solos mientras juegas: vuelve a Analizar → Traducir → Aplicar.</p>` : "")
      + (a.motor === "Kirikiri" ? `<p class="ayuda" style="margin-top:8px">La traducción va en un parche aparte (patchN.xp3); los .xp3 del juego no se tocan.</p>` : "")
      + (a.motor === "AliceSoft" ? `<p class="ayuda" style="margin-top:8px">Se traducen los diálogos. Al aplicar, REX agrega á é í ó ú ñ ¿ ¡ a la letra del juego y guarda los originales en «REX_original».</p>` : "")
      + (a.motor === "Unity" ? `<p class="ayuda" style="margin-top:8px">REX puso BepInEx y XUnity en el juego: con REX abierto, lo que salga en pantalla se traduce en vivo. «Aplicar» lo deja traducido aunque REX esté cerrado; «Deshacer» quita todo.</p>` : "")
      + (a.motor === "Godot" ? `<p class="ayuda" style="margin-top:8px">REX leyó los textos del juego sin cambiar sus archivos. Si al jugar sale algo más, se anota solo, y con REX abierto se traduce en el momento.</p>` : "")
      + (a.motor === "Wolf RPG" ? `<p class="ayuda" style="margin-top:8px">Se traducen mensajes, opciones, textos en pantalla y la base de datos (objetos, habilidades, menús). Lo que el juego usa como dato o nombre de archivo no se toca. Los originales quedan en «REX_original/wolf». En juegos Wolf viejos (antes de la 3.0) las tildes y la ñ salen sin tilde porque el juego no las puede mostrar.</p>` : "")
      + (fichaTr?.espanol ? `<p class="ayuda" style="margin-top:8px;color:var(--warn)">Según ${fichaTr.tienda === "gog" ? "GOG" : "Steam"}, este juego ya viene en español. Búscalo en sus opciones de idioma antes de gastar en traducirlo.</p>` : "")
      + (a.muestras.length ? `<p class="ayuda" style="margin-top:8px">Ejemplo: «${esc(a.muestras[0].slice(0, 90))}»</p>` : "");
    window.RexCompartidas?.sugerir(trCarpeta, a, info); // ¿alguien ya lo tradujo? sin frenar nada
    $("#btnAplicar").disabled = a.ya_traducidas === 0 || trCorriendo; $("#btnDeshacer").disabled = !a.respaldo;
    pintarProgreso({ total: a.unicas, hechas: a.ya_traducidas, desde_memoria: a.ya_traducidas, fallidas: 0, reintentos: 0 });
  } catch (e) { if (mio !== nAnalisis) return; info.innerHTML = `<p class="ayuda" style="color:var(--warn)">${esc(e)}</p>`; guia({ error: String(e) }); }
}
// Unity: REX no pone nada en el juego hasta que el usuario lo acepta (y avisa si hay antitrampas).
function avisoUnity(u, info) {
  const anti = u.antitrampas || [];
  info.innerHTML = `<div class="chips"><span class="chip on">Unity${u.il2cpp ? " (IL2CPP)" : " (Mono)"}</span></div>`
    + `<p class="ayuda" style="margin-top:8px">Para traducir este juego, REX tiene que poner en su carpeta BepInEx y XUnity.AutoTranslator (programas libres que se cargan dentro del juego). Se bajan de GitHub con huella comprobada y «Deshacer» los quita.</p>`
    + (anti.length ? `<p class="ayuda" style="margin-top:8px;color:var(--bad)">⚠️ Este juego trae antitrampas: ${anti.map(esc).join(", ")}. Si juegas en línea con mods puedes recibir un baneo. Úsalo solo sin conexión o en modo un jugador.</p>` : "")
    + `<div class="botones" style="margin-top:10px"><button class="boton" id="trUnityPoner">Poner el traductor en el juego</button></div>`;
  $("#trUnityPoner").onclick = async () => {
    const extra = anti.length ? `\n\n⚠️ Trae ${anti.join(", ")}: con mods en línea puedes recibir un baneo.` : "";
    if (!await confirm(`¿Poner BepInEx y XUnity en este juego?${extra}\n\n«Deshacer» lo quita todo.`) || !await RexDialogo.juegoCerrado(trCarpeta)) return;
    info.innerHTML = '<p class="ayuda">Bajando BepInEx y XUnity…</p>';
    analizarTraduccion(true);
  };
}
// Wolf empacado o Kirikiri cifrado: REX pide permiso antes de poner una herramienta en el juego.
function avisoPermiso(a, info) {
  const p = a.permiso;
  info.innerHTML = `<div class="chips"><span class="chip on">${esc(a.motor)}</span></div>`
    + `<p class="ayuda" style="margin-top:8px">${esc(p.texto)}</p>`
    + `<div class="botones" style="margin-top:10px"><button class="boton" id="trPermiso">${esc(p.boton)}</button></div>`;
  $("#trPermiso").onclick = async () => {
    if (!await confirm(p.pregunta)) return;
    info.innerHTML = '<p class="ayuda">Preparando el juego…</p>';
    analizarTraduccion(true);
  };
}
const pintaTags = s => esc(s).replace(/(&lt;[^&]+&gt;|\\[A-Za-z]+(\[[^\]]*\])?|\{\w+\}|%\d+)/g, m => `<code class="tag">${m}</code>`);
const duracion = s => s == null ? "—" : s < 60 ? s + " s" : s < 3600 ? Math.round(s / 60) + " min" : (s / 3600).toFixed(1).replace(".", ",") + " h";
let nLinea = 0;
function pintarProgreso(p) {
  const pr = p.total ? (p.hechas + p.fallidas) / p.total : 0;
  $("#pct").textContent = Math.floor(pr * 100) + " %";
  $("#anillo").style.strokeDashoffset = 289 * (1 - pr);
  $("#barra i").style.width = (pr * 100) + "%";
  $("#mTrad").textContent = (p.hechas || 0).toLocaleString("es");
  $("#mMem").textContent = (p.desde_memoria || 0).toLocaleString("es");
  $("#mDiv").textContent = p.reintentos || 0; $("#mFal").textContent = p.fallidas || 0;
  $("#mVel").textContent = p.frases_por_segundo ? p.frases_por_segundo.toFixed(1).replace(".", ",") : "—";
  $("#mEta").textContent = p.segundos_restantes == null ? (p.hechas > p.desde_memoria && !p.terminado ? "calculando…" : "—") : duracion(p.segundos_restantes);
}
function estadoBotones() {
  $("#btnIniciar").disabled = $("#btnPrueba").disabled = trCorriendo; $("#btnPausa").disabled = $("#btnCancelar").disabled = !trCorriendo;
  $("#btnPausa").textContent = trPausa ? "Seguir" : "Pausar"; $("#barra").classList.toggle("quieta", !trCorriendo || trPausa);
  $("#trJuego").disabled = $("#trCarpeta").disabled = trCorriendo;
  if (trCorriendo) $("#btnAplicar").disabled = $("#btnDeshacer").disabled = true;
  window.RexGuia?.pintar();
}
if (TAURI) TAURI.event.listen("traduccion-progreso", e => {
  const p = e.payload;
  pintarProgreso(p);
  if (p.mensaje) $("#trMsg").textContent = p.mensaje + (p.segundos_restantes != null && !p.terminado ? ` · quedan unos ${duracion(p.segundos_restantes)}` : "");
  const caja = $("#lineas"); $(".vacio-lineas", caja)?.remove();
  for (const [o, t] of p.muestras || []) {
    const fila = document.createElement("div"); fila.className = "linea nueva";
    fila.innerHTML = `<span class="n">${++nLinea}</span><span class="orig">${pintaTags(o)}</span><span class="trad">${pintaTags(t)}</span><span class="ok">✓</span>`;
    caja.prepend(fila); if (caja.children.length > 60) caja.lastChild.remove();
  }
  if (p.terminado) {
    trCorriendo = trPausa = false; estadoBotones(); analizarTraduccion();
    aviso(p.mensaje, p.fallidas ? "var(--warn)" : undefined);
    window.REX_EVENTO?.("traduccion-terminada", p);
  }
});
const hora = () => new Date().toLocaleTimeString("es", { hour12: false });
function linea_consola(texto) {
  const c = $("#trConsola"), d = document.createElement("div");
  const tipo = texto.startsWith("✓") ? "ok" : texto.startsWith("✗") ? "mal" : texto.startsWith("↻") || texto.startsWith("⏳") ? "aviso" : texto.startsWith("→") ? "va" : "";
  d.className = "c-linea " + tipo;
  d.innerHTML = `<span class="c-hora">[${hora()}]</span> ${esc(texto)}`;
  const abajo = c.scrollTop + c.clientHeight >= c.scrollHeight - 8;
  c.append(d); if (c.children.length > 400) c.firstChild.remove();
  if (abajo) c.scrollTop = c.scrollHeight;
}
$("#trLimpiar").onclick = () => $("#trConsola").innerHTML = "";
$("#trCopiar").onclick = () => navigator.clipboard.writeText($("#trConsola").innerText).then(() => aviso("Consola copiada"), () => aviso("No pude copiar", "var(--bad)"));
const mb = b => (b / 1048576).toFixed(1).replace(".", ",") + " MB";
if (TAURI) {
  TAURI.event.listen("traduccion-consola", e => linea_consola(e.payload.texto));
  TAURI.event.listen("traduccion-descarga", e => {
    const d = e.payload, caja = $("#trDescarga");
    if (d.listo) { caja.hidden = true; return; }
    caja.hidden = false;
    $("#dQue").textContent = "Descargando " + d.que;
    $("#dCuanto").textContent = d.total ? `${mb(d.hechos)} de ${mb(d.total)} · ${Math.floor(d.hechos / d.total * 100)} %${RexTiempo.falta("tr-" + d.que, d.hechos, d.total)}` : mb(d.hechos);
    $("#dBarra").style.width = d.total ? (d.hechos / d.total * 100) + "%" : "30%";
  });
}
// prueba = solo los primeros N textos (traducción de prueba); luego «Traducir» sigue sin repetir.
async function iniciarTraduccion(prueba) {
  if (!trCarpeta) return aviso("Primero elige un juego", "var(--warn)");
  if (faltaClave()) return;
  const respaldo = respaldoTr(); if (respaldo === undefined) return;
  // Se marca antes de pedirlo: si todo está en memoria, el aviso de «terminado» puede llegar primero.
  if (trCorriendo) return;
  trCorriendo = true; trPausa = false; nLinea = 0; $("#lineas").innerHTML = ""; $("#trMsg").textContent = "Preparando…"; estadoBotones();
  try {
    await invoke("traduccion_iniciar", { carpeta: trCarpeta, cfg: configTr(), respaldo, ...idiomas(), prueba: prueba || null });
  } catch (e) { trCorriendo = false; $("#trMsg").textContent = ""; estadoBotones(); $("#btnAplicar").disabled = $("#btnDeshacer").disabled = false; aviso(String(e), "var(--bad)"); }
}
$("#btnIniciar").onclick = () => iniciarTraduccion();
$("#btnPrueba").onclick = () => iniciarTraduccion(200);
$("#btnPausa").onclick = () => { trPausa = !trPausa; invoke("traduccion_pausar", { pausa: trPausa }); estadoBotones(); $("#trMsg").textContent = trPausa ? "En pausa." : "Siguiendo…"; };
$("#btnCancelar").onclick = () => { invoke("traduccion_cancelar"); $("#trMsg").textContent = "Cancelando al terminar el lote actual…"; };
$("#trProbar").onclick = async () => {
  if (faltaClave()) return;
  const b = $("#trProbar"); b.disabled = true; b.textContent = "Probando…"; linea_consola("Probando la conexión con " + $("#proveedores .activo").textContent + "…");
  try { const r = await invoke("traduccion_probar", { cfg: configTr(), ...idiomas() }); aviso("✓ Funciona: «" + r + "»"); }
  catch (e) { aviso(String(e), "var(--bad)"); }
  b.disabled = false; b.textContent = "Probar conexión";
};
$("#btnAplicar").onclick = async () => {
  if (!await confirm("¿Escribir la traducción en el juego?\n\nREX guarda una copia del original y puedes deshacerlo cuando quieras.") || !await RexDialogo.juegoCerrado(trCarpeta)) return;
  try { const carpeta = trCarpeta, r = await invoke("traduccion_aplicar", { carpeta, ...idiomas() }); aviso(r); $("#trMsg").textContent = r; analizarTraduccion(); window.REX_EVENTO?.("traduccion-aplicada", { carpeta }); }
  catch (e) { aviso(String(e), "var(--bad)"); }
};
$("#trImportar").onclick = async () => {
  const archivo = await TAURI.dialog.open({ title: "Elige la traducción vieja (.json)", filters: [{ name: "Catálogo de traducción", extensions: ["json"] }] });
  if (!archivo) return;
  try { const r = await invoke("traduccion_importar_catalogo", { archivo }); aviso(r); $("#trMsg").textContent = r; analizarTraduccion(); }
  catch (e) { aviso(String(e), "var(--bad)"); }
};
$("#btnDeshacer").onclick = async () => {
  if (!await confirm("¿Devolver el juego a su idioma original?")) return;
  try { const carpeta = trCarpeta, r = await invoke("traduccion_deshacer", { carpeta }); window.REX_EVENTO?.("traduccion-quitada", { carpeta }); aviso(r); $("#trMsg").textContent = r; analizarTraduccion(); }
  catch (e) { aviso(String(e), "var(--bad)"); }
};

/* ---------- guardados y cheats (real) ---------- */
let chCarpeta = "", chArchivo = "", chOrig = null, chEd = null, chTipo = "objeto", chPaquete = "rpgmaker";
const clonar = o => JSON.parse(JSON.stringify(o));
function llenarJuegosCh() {
  const sel = $("#chJuego");
  sel.innerHTML = '<option value="">Elige un juego…</option>' + JUEGOS.map(j => `<option value="${esc(j.carpeta)}">${esc(j.nombre)}${j.motor ? " · " + esc(j.motor) : ""}</option>`).join("")
    + (chCarpeta && !JUEGOS.some(j => j.carpeta === chCarpeta) ? `<option value="${esc(chCarpeta)}">${esc(chCarpeta.split(/[\\/]/).pop())}</option>` : "");
  sel.value = chCarpeta;
}
/** Pasa a otro juego; si hay cambios sin guardar, pregunta antes de perderlos. */
async function chCambiar(carpeta) {
  const ok = await chSoltar();
  if (ok) { chCarpeta = carpeta; chArchivo = ""; }
  llenarJuegosCh();
  if (ok) cargarPartidas();
}
const chSoltar = async () => !(pendientes().length || fiPendientes().length) || await confirm("Tienes cambios sin guardar en otra partida. ¿Descartarlos?");
function cheatsJuego(carpeta) { ir("guardados"); return chCambiar(carpeta); }
$("#chJuego").onchange = e => chCambiar(e.target.value);
$("#chCarpeta").onclick = async () => { const c = await elegirCarpeta("Elige la carpeta del juego"); if (c) chCambiar(c); };
const fechaCorta = s => new Date(s * 1000).toLocaleString("es", { day: "numeric", month: "short", hour: "2-digit", minute: "2-digit" });
let chTurno = 0; // si llega tarde la respuesta de otro juego o de otra partida, no se pinta
async function cargarPartidas(elegir) {
  const caja = $("#chPartidas"), turno = ++chTurno; chMostrar(null); $("#chMotor").textContent = "";
  if (!chCarpeta) { caja.innerHTML = '<p class="ayuda">Elige un juego para ver sus partidas guardadas.</p>'; return; }
  caja.innerHTML = '<div class="esqueleto"></div><div class="esqueleto" style="width:70%"></div>';
  try {
    const l = await invoke("cheats_listar", { carpeta: chCarpeta });
    if (turno !== chTurno) return;
    chPaquete = l.tipo;
    $("#chMotor").innerHTML = `<span class="etiqueta e-ok">${esc(l.motor)}</span> ${l.familia && !["otro", "rpgmv"].includes(l.familia) && l.tipo === "ficha" ? "editor de guardados " + esc(l.motor.split(" · ")[0]) : l.tipo === "ficha" ? "perfil del juego listo" : "paquete de cheats listo"}<br><small>${esc(l.carpeta)}</small>`
      + (l.familia === "unity" ? `<br><button class="boton sec mini2" id="chUnityVivo" style="margin-top:6px" title="Cheats de Unity por memoria: buscar campos del juego, dinero, vida…">🎮 Cheats Unity en vivo</button>`
        : l.familia && l.familia !== "otro" && l.familia !== "rpgmv" ? `<br><button class="boton sec mini2" id="chUnityVivo" style="margin-top:6px" title="Cheats por memoria con el juego abierto: dinero, vida…">🎮 Cheats en vivo</button>` : "");
    if ($("#chUnityVivo")) $("#chUnityVivo").onclick = () => window.abrirTrucosMemoria?.();
    caja.innerHTML = l.guardados.map((g, i) => `<button class="partida" data-a="${esc(g.archivo)}"${g.copias ? " data-copias" : ""} style="animation-delay:${i * .04}s">
      <b>${esc(g.titulo)}</b><small>${fechaCorta(g.fecha)} · ${(g.tam / 1024).toFixed(0)} KB${g.copias ? " · tiene copias" : ""}</small></button>`).join("")
      || `<p class="ayuda">No hay partidas guardadas todavía.${l.familia === "unity" ? " Juega y guarda una vez, o usa «🎮 Cheats Unity en vivo» con el juego abierto." : ""}</p>`;
    $$(".partida", caja).forEach(b => b.onclick = () => abrirPartida(b.dataset.a));
    if (elegir) abrirPartida(elegir);
  } catch (e) { if (turno !== chTurno) return; caja.innerHTML = `<p class="ayuda" style="color:var(--warn)">${esc(e)}</p>`; }
}
async function abrirPartida(archivo) {
  if (!await chSoltar()) return;
  const turno = ++chTurno;
  $$(".partida").forEach(b => b.classList.toggle("activo", b.dataset.a === archivo));
  if (chPaquete === "ficha") return abrirFicha(archivo, turno);
  try {
    const e = await invoke("cheats_leer", { carpeta: chCarpeta, archivo });
    if (turno !== chTurno) return;
    chArchivo = archivo; chMostrar(e);
    $("#chDeshacer").disabled = !chHayCopias(archivo);
  } catch (e) { if (turno === chTurno) { chMostrar(null); aviso(String(e), "var(--bad)"); } }
}
const chHayCopias = archivo => $(`.partida[data-a="${CSS.escape(archivo)}"]`)?.hasAttribute("data-copias");
/** Un clic doble no guarda ni deshace dos veces: el botón espera a que termine. */
function chUnaVez(sel, hacer) {
  let en = false;
  $(sel).onclick = async () => { if (en) return; en = true; try { await hacer(); } finally { en = false; } };
}
function chMostrar(e) {
  chOrig = e; chEd = e && clonar(e); fiOrig = fiEd = null; $("#chFicha").hidden = true;
  $("#chVacio").hidden = !!e; $("#chContenido").hidden = !e; $("#chDiff").hidden = true;
  if (e) { pintarCheats(); moverSegmento(); }
}
$$("#chPestanas .pestana").forEach(p => p.onclick = () => {
  $$("#chPestanas .pestana").forEach(x => x.classList.toggle("activo", x === p));
  $$(".ch-tab").forEach(t => t.hidden = t.dataset.t !== p.dataset.t); moverSegmento();
});
$$("#chTipo button").forEach(b => b.onclick = () => { chTipo = b.dataset.tipo; $$("#chTipo button").forEach(x => x.classList.toggle("activo", x === b)); moverMarca($("#chTipo")); pintarObjetos(); });
const cambio = (a, b) => JSON.stringify(a) !== JSON.stringify(b);
function filaNum(clave, nombre, valor, original, extra = "") {
  return `<div class="ch-fila ${cambio(valor, original) ? "cambiada" : ""}"><span class="nom">${esc(nombre)}</span>${extra}
    <input class="entrada num" type="number" data-k="${esc(clave)}" value="${esc(valor)}"><span class="antes">${cambio(valor, original) ? "antes " + esc(original) : ""}</span></div>`;
}
function pintarObjetos() {
  const q = $("#chBuscaObj").value.toLowerCase();
  const lista = chEd.objetos.map((o, i) => [o, i]).filter(([o]) => o.tipo === chTipo && (o.nombre || "#" + o.id).toLowerCase().includes(q));
  $("#chObjetos").innerHTML = lista.slice(0, 300).map(([o, i]) => filaNum("o" + i, o.nombre || `#${o.id}`, o.cantidad, chOrig.objetos[i].cantidad,
    `<button class="mini-b" data-max="${i}" title="Poner 99">99</button>`)).join("") || '<p class="ayuda">Nada por aquí.</p>';
  $$("#chObjetos input").forEach(inp => inp.onchange = () => { chEd.objetos[+inp.dataset.k.slice(1)].cantidad = Math.max(0, Math.min(9999, Math.round(+inp.value || 0))); pintarObjetos(); actualizarPend(); });
  $$("#chObjetos [data-max]").forEach(b => b.onclick = () => { chEd.objetos[+b.dataset.max].cantidad = 99; pintarObjetos(); actualizarPend(); });
}
const nombreHab = id => (chEd.habilidades_bd.find(h => h[0] === id) || [0, `Habilidad #${id}`])[1];
function pintarGrupo() {
  const opciones = chEd.habilidades_bd.map(([id, n]) => `<option value="${esc(id)}">${esc(n)}</option>`).join("");
  $("#chGrupo").innerHTML = chEd.personajes.map((p, i) => `<div class="pj">
      ${filaNum("p" + i, p.nombre || `Personaje ${p.indice}`, p.nivel, chOrig.personajes[i].nivel, '<small class="ayuda">nivel</small>')}
      <div class="habs">${(p.habilidades || []).map(h => `<span class="chip hab ${chOrig.personajes[i].habilidades.includes(h) ? "" : "nueva"}">${esc(nombreHab(h))}<button data-quita="${i}:${h}" title="Olvidar">×</button></span>`).join("")
        || '<small class="ayuda">Sin habilidades</small>'}
        ${opciones ? `<select class="entrada mini-sel" data-agrega="${i}"><option value="">＋ Enseñar habilidad…</option>${opciones}</select>` : ""}</div></div>`).join("")
    || '<p class="ayuda">No hay personajes en el grupo.</p>';
  $$("#chGrupo input").forEach(inp => inp.onchange = () => { chEd.personajes[+inp.dataset.k.slice(1)].nivel = Math.max(1, Math.min(99, Math.round(+inp.value || 1))); pintarGrupo(); actualizarPend(); });
  $$("#chGrupo [data-quita]").forEach(b => b.onclick = () => { const [i, h] = b.dataset.quita.split(":").map(Number); const p = chEd.personajes[i]; p.habilidades = p.habilidades.filter(x => x !== h); pintarGrupo(); actualizarPend(); });
  $$("#chGrupo [data-agrega]").forEach(sel => sel.onchange = () => { const p = chEd.personajes[+sel.dataset.agrega], h = +sel.value; if (h && !p.habilidades.includes(h)) p.habilidades.push(h); pintarGrupo(); actualizarPend(); });
}
function pintarAmor() {
  const ids = new Set(chEd.relaciones);
  $("#chTabAmor").hidden = !ids.size;
  $("#chAmor").innerHTML = chEd.variables.map((v, i) => [v, i]).filter(([v]) => ids.has(v.id)).map(([v, i]) => {
    const n = typeof v.valor === "number" ? v.valor : 0, ancho = Math.max(0, Math.min(100, n));
    return `<div class="ch-fila amor ${cambio(v.valor, chOrig.variables[i].valor) ? "cambiada" : ""}"><span class="nom">❤ ${esc(v.nombre)}</span>
      <span class="corazon"><i style="width:${ancho}%"></i></span><input class="entrada num" type="number" data-k="a${i}" value="${esc(n)}">
      <span class="antes">${cambio(v.valor, chOrig.variables[i].valor) ? "antes " + esc(chOrig.variables[i].valor ?? 0) : ""}</span></div>`;
  }).join("") || '<p class="ayuda">Este juego no tiene variables con nombre de relación.</p>';
  $$("#chAmor input").forEach(inp => inp.onchange = () => { chEd.variables[+inp.dataset.k.slice(1)].valor = +inp.value || 0; pintarCheats(); });
}
$$("[data-amor]").forEach(b => b.onclick = () => {
  const ids = new Set(chEd.relaciones), v = b.dataset.amor;
  chEd.variables.forEach(x => { if (ids.has(x.id)) x.valor = v[0] === "+" ? (+x.valor || 0) + +v.slice(1) : +v; }); pintarCheats();
});
function pintarMundo() {
  const q = $("#chBuscaMundo").value.toLowerCase(), ok = v => (v.id + " " + v.nombre).toLowerCase().includes(q);
  $("#chSwitches").innerHTML = chEd.interruptores.map((v, i) => [v, i]).filter(([v]) => ok(v)).slice(0, 300).map(([v, i]) =>
    `<label class="ch-fila ${cambio(v.valor, chOrig.interruptores[i].valor) ? "cambiada" : ""}"><span class="nom"><small>${v.id}</small> ${esc(v.nombre || "(sin nombre)")}</span>
      <input type="checkbox" class="ch-sw" data-i="${i}" ${v.valor ? "checked" : ""}><i class="sw"></i></label>`).join("") || '<p class="ayuda">Nada por aquí.</p>';
  $("#chVars").innerHTML = chEd.variables.map((v, i) => [v, i]).filter(([v]) => ok(v)).slice(0, 300).map(([v, i]) =>
    typeof (v.valor ?? 0) === "number" ? filaNum("v" + i, `${v.id} ${v.nombre || "(sin nombre)"}`, v.valor ?? 0, chOrig.variables[i].valor ?? 0)
      : `<div class="ch-fila"><span class="nom">${v.id} ${esc(v.nombre)}</span><small class="ayuda">${esc(JSON.stringify(v.valor)).slice(0, 30)} (no editable)</small></div>`).join("") || '<p class="ayuda">Nada por aquí.</p>';
  $$("#chSwitches input").forEach(c => c.onchange = () => { chEd.interruptores[+c.dataset.i].valor = c.checked; pintarMundo(); actualizarPend(); });
  $$("#chVars input").forEach(inp => inp.onchange = () => { chEd.variables[+inp.dataset.k.slice(1)].valor = +inp.value || 0; pintarMundo(); actualizarPend(); });
}
function pintarCheats() {
  $("#chOro").value = chEd.oro; $("#chOro").classList.toggle("cambiada", chEd.oro !== chOrig.oro);
  pintarObjetos(); pintarGrupo(); pintarAmor(); pintarMundo(); actualizarPend();
}
$("#chBuscaObj").oninput = pintarObjetos; $("#chBuscaMundo").oninput = pintarMundo;
const chOroTope = () => Math.max(99999999, chOrig.oro); // si el juego ya deja tener más, no se baja
$("#chOro").onchange = e => { chEd.oro = Math.max(0, Math.min(chOroTope(), Math.round(+e.target.value || 0))); pintarCheats(); };
$$("[data-oro]").forEach(b => b.onclick = () => {
  const v = b.dataset.oro; chEd.oro = Math.min(chOroTope(), v[0] === "+" ? chEd.oro + +v.slice(1) : v[0] === "*" ? chEd.oro * +v.slice(1) : +v); pintarCheats();
});
$("#chTodo99").onclick = () => { chEd.objetos.forEach(o => { if (o.tipo === chTipo && o.cantidad > 0) o.cantidad = Math.max(99, o.cantidad); }); pintarCheats(); };
$("#chTodos1").onclick = () => { chEd.objetos.forEach(o => { if (o.tipo === chTipo && o.cantidad === 0 && o.nombre) o.cantidad = 1; }); pintarCheats(); };
$("#chNivel99").onclick = () => { chEd.personajes.forEach(p => p.nivel = Math.max(99, p.nivel)); pintarCheats(); };
/** Lista de cambios: [texto, antes, después] y el objeto para Rust. */
function pendientes() {
  if (!chEd) return [];
  const v = [];
  if (chEd.oro !== chOrig.oro) v.push(["Oro", chOrig.oro, chEd.oro]);
  chEd.objetos.forEach((o, i) => o.cantidad !== chOrig.objetos[i].cantidad && v.push([o.nombre || `${o.tipo} #${o.id}`, chOrig.objetos[i].cantidad, o.cantidad]));
  chEd.personajes.forEach((p, i) => p.nivel !== chOrig.personajes[i].nivel && v.push([`${p.nombre} (nivel)`, chOrig.personajes[i].nivel, p.nivel]));
  chEd.personajes.forEach((p, i) => {
    const o = chOrig.personajes[i].habilidades;
    p.habilidades.filter(h => !o.includes(h)).forEach(h => v.push([`${p.nombre} aprende`, "—", nombreHab(h)]));
    o.filter(h => !p.habilidades.includes(h)).forEach(h => v.push([`${p.nombre} olvida`, nombreHab(h), "—"]));
  });
  chEd.interruptores.forEach((s, i) => cambio(s.valor, chOrig.interruptores[i].valor) && v.push([`Interruptor ${s.id} ${s.nombre}`, chOrig.interruptores[i].valor ? "ON" : "OFF", s.valor ? "ON" : "OFF"]));
  chEd.variables.forEach((s, i) => cambio(s.valor, chOrig.variables[i].valor) && v.push([`${chEd.relaciones.includes(s.id) ? "❤" : "Variable " + s.id} ${s.nombre}`, chOrig.variables[i].valor ?? 0, s.valor]));
  return v;
}
function actualizarPend() {
  const p = pendientes();
  $("#chPend").innerHTML = p.length ? `<b>${p.length}</b> cambio(s) sin guardar <a href="#" id="chVer">ver antes/después</a>` : "Sin cambios";
  $("#chGuardar").disabled = $("#chDescartar").disabled = !p.length;
  const ver = $("#chVer"); if (ver) ver.onclick = ev => { ev.preventDefault(); const d = $("#chDiff"); d.hidden = !d.hidden; pintarDiff(); };
  if (!$("#chDiff").hidden) pintarDiff();
}
function pintarDiff() {
  $("#chDiff").innerHTML = pendientes().map(([t, a, b]) => `<div><span>${esc(t)}</span><s>${esc(a)}</s><b>→ ${esc(b)}</b></div>`).join("");
}
$("#chDescartar").onclick = () => { chEd = clonar(chOrig); pintarCheats(); $("#chDiff").hidden = true; };
// Partida con el juego abierto: se puede, pero hay que recargarla desde la pantalla de título.
const AB_PARTIDA = { texto: "Lo mejor es cerrarlo. Si guardas igual, vuelve a la pantalla de título y carga la partida para ver los cambios; si el juego guarda antes, se pierden (puedes repetirlos).", si: "Guardar igual" };
chUnaVez("#chGuardar", async () => {
  const p = pendientes(); if (!p.length) return;
  if (window.RexAjustes?.v?.["ch.confirmar"] !== false && !await confirm(`¿Guardar ${p.length} cambio(s) en la partida?\n\nREX hará una copia de la partida y podrás deshacerlo.`)) return;
  if (!await RexDialogo.juegoCerrado(chCarpeta, AB_PARTIDA)) return;
  const cambios = {
    oro: chEd.oro !== chOrig.oro ? chEd.oro : null,
    objetos: chEd.objetos.filter((o, i) => o.cantidad !== chOrig.objetos[i].cantidad),
    personajes: chEd.personajes.map((x, i) => [x, chOrig.personajes[i]]).filter(([x, o]) => x.nivel !== o.nivel || cambio(x.habilidades, o.habilidades))
      .map(([x, o]) => ({ ...x, hp: 0, mp: -1, nivel: x.nivel !== o.nivel ? x.nivel : 0, habilidades: cambio(x.habilidades, o.habilidades) ? x.habilidades : null })),
    variables: chEd.variables.filter((x, i) => cambio(x.valor, chOrig.variables[i].valor)),
    interruptores: chEd.interruptores.filter((x, i) => cambio(x.valor, chOrig.interruptores[i].valor)),
  };
  try {
    const r = await invoke("cheats_guardar", { carpeta: chCarpeta, archivo: chArchivo, cambios });
    aviso(`💾 Guardado: ${r.cambios.length} cambio(s). Copia: ${r.copia}`);
    if (r.aviso) aviso("⚠ " + r.aviso, "var(--warn, #f5b14c)");
    window.REX_EVENTO?.("cheat-guardado", r);
    chEd = chOrig = null; await cargarPartidas(chArchivo);
  } catch (e) { aviso(String(e), "var(--bad)"); }
});
chUnaVez("#chDeshacer", async () => {
  if (!await confirm("¿Volver la partida a como estaba antes del último cambio de REX?")) return;
  try { aviso(await invoke("cheats_deshacer", { carpeta: chCarpeta, archivo: chArchivo })); chEd = chOrig = null; await cargarPartidas(chArchivo); }
  catch (e) { aviso(String(e), "var(--bad)"); }
});

/* perfiles de juegos concretos (Planet Lust, Price for Freedom…): ficha genérica */
let fiOrig = null, fiEd = null, fiSec = 0;
async function abrirFicha(archivo, turno) {
  try {
    const f = await invoke("cheats_ficha", { carpeta: chCarpeta, archivo });
    if (turno !== chTurno) return;
    chArchivo = archivo; chMostrar(null);
    fiOrig = f; fiEd = clonar(f); fiSec = 0;
    $("#chVacio").hidden = true; $("#chFicha").hidden = false; $("#fiDiff").hidden = true;
    $("#fiExplica").innerHTML = `🎮 <b>${esc(f.perfil)}</b>: cambia los números que quieras. Lo cambiado se marca en color y no se escribe nada hasta que pulses «Guardar cambios». Pasa el ratón por cada sección para leer qué hace.`;
    $("#fiMisBarra").hidden = !/price for freedom/i.test(f.perfil); $("#fiMis").hidden = true; $("#fiSeccion").hidden = false; $("#fiMisiones").textContent = "📜 Mis misiones";
    $("#fiDeshacer").disabled = !chHayCopias(archivo);
    pintarFicha();
  } catch (e) { if (turno === chTurno) { chMostrar(null); aviso(String(e), "var(--bad)"); } }
}
function pintarFicha() {
  $("#fiPestanas").innerHTML = fiEd.secciones.map((s, i) => `<button class="pestana ${i === fiSec ? "activo" : ""}" data-s="${i}">${esc(s.titulo)}</button>`).join("");
  $$("#fiPestanas button").forEach(b => b.onclick = () => { fiSec = +b.dataset.s; pintarFicha(); });
  const s = fiEd.secciones[fiSec], o = fiOrig.secciones[fiSec];
  if (!s) return;
  $("#fiSeccion").innerHTML = `<div class="explica" style="margin-bottom:10px">${esc(s.explica)}</div>
    <div class="botones" style="margin-bottom:10px"><input class="entrada" id="fiBusca" placeholder="Buscar…" style="flex:1">
      ${/^Unity ·/.test(fiOrig.perfil) ? "" : '<button class="boton sec mini2" id="fiMax">Todo al máximo</button>'}<button class="boton sec mini2" id="fiRest">Restaurar sección</button></div>
    <div class="ch-lista" id="fiCampos"></div>`;
  // «⭐ Lo más común» repite datos de otras pestañas: se mantienen iguales.
  const igualar = cs => { const v = new Map(cs.map(c => [c.clave, c.valor])); fiEd.secciones.forEach(s2 => s2.campos.forEach(c2 => { if (v.has(c2.clave)) c2.valor = v.get(c2.clave); })); };
  const pintarCampos = () => {
    const q = ($("#fiBusca").value || "").toLowerCase();
    $("#fiCampos").innerHTML = s.campos.map((c, i) => [c, i]).filter(([c]) => c.nombre.toLowerCase().includes(q)).map(([c, i]) => {
      const a = o.campos[i].valor, cam = c.valor !== a;
      return `<div class="ch-fila ${cam ? "cambiada" : ""}"><span class="nom" title="${esc(c.nombre)}">${esc(c.nombre)}</span><small class="ayuda">${c.min}–${c.max}</small>
        <input class="entrada num" type="number" step="${c.entero ? 1 : "any"}" min="${esc(c.min)}" max="${esc(c.max)}" data-i="${i}" value="${esc(c.valor)}">
        <span class="antes">${cam ? "antes " + a : ""}</span></div>`;
    }).join("") || '<p class="ayuda">Nada por aquí.</p>';
    $$("#fiCampos input").forEach(inp => inp.onchange = () => {
      const c = s.campos[+inp.dataset.i]; let v = +inp.value; if (!isFinite(v)) v = c.valor;
      c.valor = Math.max(c.min, Math.min(c.max, c.entero ? Math.round(v) : v));
      igualar([c]); pintarCampos(); fiActualizar();
    });
  };
  $("#fiBusca").oninput = pintarCampos;
  if ($("#fiMax")) $("#fiMax").onclick = () => { s.campos.forEach(c => c.valor = Math.max(c.max, c.valor)); igualar(s.campos); pintarCampos(); fiActualizar(); };
  $("#fiRest").onclick = () => { s.campos.forEach((c, i) => c.valor = o.campos[i].valor); igualar(s.campos); pintarCampos(); fiActualizar(); };
  pintarCampos(); fiActualizar();
}
function fiPendientes() {
  if (!fiEd) return [];
  const v = [];
  const vistos = new Set();
  fiEd.secciones.forEach((s, si) => s.campos.forEach((c, i) => { const a = fiOrig.secciones[si].campos[i].valor; if (c.valor !== a && !vistos.has(c.clave)) { vistos.add(c.clave); v.push([`${s.titulo} · ${c.nombre}`, a, c.valor, c.clave]); } }));
  return v;
}
function fiActualizar() {
  const p = fiPendientes();
  $("#fiPend").innerHTML = p.length ? `<b>${p.length}</b> cambio(s) sin guardar <a href="#" id="fiVer">ver antes/después</a>` : "Sin cambios";
  $("#fiGuardar").disabled = $("#fiDescartar").disabled = !p.length;
  const ver = $("#fiVer"); if (ver) ver.onclick = ev => { ev.preventDefault(); $("#fiDiff").hidden = !$("#fiDiff").hidden; fiDiff(); };
  if (!$("#fiDiff").hidden) fiDiff();
}
const fiDiff = () => $("#fiDiff").innerHTML = fiPendientes().map(([t, a, b]) => `<div><span>${esc(t)}</span><s>${a}</s><b>→ ${b}</b></div>`).join("");
$("#fiDescartar").onclick = () => { fiEd = clonar(fiOrig); $("#fiDiff").hidden = true; pintarFicha(); };
chUnaVez("#fiGuardar", async () => {
  const p = fiPendientes(); if (!p.length) return;
  if (window.RexAjustes?.v?.["ch.confirmar"] !== false && !await confirm(`¿Guardar ${p.length} cambio(s) en la partida?\n\nREX hará una copia y podrás deshacerlo.`)) return;
  if (!await RexDialogo.juegoCerrado(chCarpeta, AB_PARTIDA)) return;
  try {
    const r = await invoke("cheats_ficha_guardar", { carpeta: chCarpeta, archivo: chArchivo, cambios: Object.fromEntries(p.map(x => [x[3], x[2]])), vistos: Object.fromEntries(p.map(x => [x[3], x[1]])) });
    aviso(`💾 Guardado: ${r.cambios.length} cambio(s). Copia: ${r.copia}`); if (r.aviso) aviso("⚠ " + r.aviso, "var(--warn, #f5b14c)"); window.REX_EVENTO?.("cheat-guardado", r); fiEd = fiOrig = null; await cargarPartidas(chArchivo);
  } catch (e) { aviso(String(e), "var(--bad)"); if (/volvió a guardar/.test(e)) await abrirFicha(chArchivo, chTurno); }
});
/* Misiones (Price for Freedom): hechas, en curso y qué falta para empezar las demás. Solo lee la partida. */
let misInforme = null, misFiltro = "llevo", misInternas = false;
$("#fiMisiones").onclick = async () => {
  if (!$("#fiMis").hidden) { $("#fiMis").hidden = true; $("#fiSeccion").hidden = false; $("#fiMisiones").textContent = "📜 Mis misiones"; return; }
  try {
    misInforme = await invoke("cheats_misiones", { carpeta: chCarpeta, archivo: chArchivo });
    $("#fiMis").hidden = false; $("#fiSeccion").hidden = true; $("#fiMisiones").textContent = "⬅ Volver al editor";
    pintarMisiones();
  } catch (e) { aviso(String(e), "var(--bad)"); }
};
function pintarMisiones() {
  const r = misInforme, ICO = { hecha: "✅", en_curso: "🟡", fallida: "❌", sin_empezar: "⬜" };
  const TXT = { hecha: "Hecha", en_curso: "En curso", fallida: "Fallida", sin_empezar: "Sin empezar" };
  const OBJ = { hecho: "✅", en_curso: "▶", fallido: "❌", pendiente: "⬜" };
  const filtros = [["llevo", `🟡 Las que llevo (${r.en_curso})`], ["faltan", `⬜ Me faltan (${r.sin_empezar})`], ["hechas", `✅ Hechas (${r.hechas + r.fallidas})`], ["todas", "Todas"]];
  const pasa = m => misFiltro === "todas" || (misFiltro === "llevo" && m.estado === "en_curso") || (misFiltro === "faltan" && m.estado === "sin_empezar") || (misFiltro === "hechas" && (m.estado === "hecha" || m.estado === "fallida"));
  const ver = r.misiones.filter(m => (misInternas || !m.interna) && pasa(m));
  const req = q => (q.cumple === true ? "✔" : q.cumple === false ? "✖" : "•") + " " + esc(q.texto);
  $("#fiMis").innerHTML = `<div class="explica">📜 <b>Misiones de ${esc(r.juego)}</b> (día ${Math.floor(r.dia)}). REX solo lee la partida, no cambia nada. Los textos salen del propio juego (en inglés). En «Me faltan» ves qué pide el juego para que empiece cada una: ✔ ya lo cumples, ✖ aún no, • REX no lo puede comprobar. Algunas condiciones son alternativas (basta una).</div>
    <div class="pestanas">${filtros.map(([k, t]) => `<button class="pestana ${k === misFiltro ? "activo" : ""}" data-f="${k}">${t}</button>`).join("")}</div>
    <label class="ayuda"><input type="checkbox" id="misInt" ${misInternas ? "checked" : ""}> Mostrar misiones internas del juego (sin objetivos)</label>
    <div class="ch-lista">${ver.map(m => `<details class="ch-fila" style="display:block">
      <summary><b>${ICO[m.estado]} ${esc(m.nombre)}</b> <small class="ayuda">${TXT[m.estado]}${m.mecenas ? " · contenido de mecenas" : ""}</small></summary>
      ${m.descripcion ? `<p class="ayuda">${esc(m.descripcion)}</p>` : ""}
      ${m.objetivos.length ? `<p><b>Qué hay que hacer</b></p><ul>${m.objetivos.map(o => `<li>${OBJ[o.estado]} ${esc(o.texto)}${o.detalle ? `<br><small class="ayuda">${esc(o.detalle)}</small>` : ""}</li>`).join("")}</ul>` : ""}
      ${m.requisitos.length ? `<p><b>Para que empiece</b></p><ul>${m.requisitos.map(q => `<li>${req(q)}</li>`).join("")}</ul>` : (m.estado === "sin_empezar" ? '<p class="ayuda">El juego no pide nada especial: empieza al hablar con alguien o al llegar a un sitio.</p>' : "")}
      ${m.empieza_en.length && m.estado === "sin_empezar" ? `<p class="ayuda">Empieza en: ${m.empieza_en.map(esc).join(", ")}</p>` : ""}
    </details>`).join("") || '<p class="ayuda">Nada por aquí.</p>'}</div>`;
  $$("#fiMis [data-f]").forEach(b => b.onclick = () => { misFiltro = b.dataset.f; pintarMisiones(); });
  $("#misInt").onchange = e => { misInternas = e.target.checked; pintarMisiones(); };
}
chUnaVez("#fiDeshacer", async () => {
  if (!await confirm("¿Volver la partida a como estaba antes del último cambio de REX?")) return;
  try { aviso(await invoke("cheats_deshacer", { carpeta: chCarpeta, archivo: chArchivo })); fiEd = fiOrig = null; await cargarPartidas(chArchivo); }
  catch (e) { aviso(String(e), "var(--bad)"); }
});

/* ---------- paleta Ctrl+K ---------- */
const COMANDOS = [["Ir a Inicio", () => ir("inicio")], ["Juegos", () => ir("biblioteca")],
  ["Agregar juego a la biblioteca", () => { ir("biblioteca"); $("#bibAgregar").click(); }], ["Buscar juegos en una carpeta", () => { ir("biblioteca"); $("#bibEscanear").click(); }], ["Abrir juego (elegir carpeta)", () => { ir("motores"); $("#zona").click(); }],
  ["Comprobar Ollama", () => { ir("inicio"); comprobarOllama(); }], ["Traducir", () => ir("traducir")], ["Guardados y cheats", () => ir("guardados")],
  ["Estilo Neón", () => tema("neon")], ["Estilo Pop", () => tema("pop")], ["Estilo Suave", () => tema("suave")],
  ["Fondo: Ojo de luz", () => escena("ojo")], ["Fondo: Agujero negro", () => escena("agujero")], ["Fondo del estilo", () => escena("estilo")], ["Ajustes", () => ir("ajustes")], ["Sala: ruleta, plan, listas y juegos", () => ir("sala")]];
let pSel = 0, filtrados = [];
const deComando = c => ({ t: c[0], f: c[1] });
// Lo que se ve: los resultados de RexBuscar (lo que escribiste, con tus palabras) o, sin él, los comandos.
function pintarPaleta() {
  const texto = $("#paletaTxt").value, q = texto.trim().toLowerCase();
  filtrados = window.RexBuscar ? RexBuscar.buscar(texto) : COMANDOS.filter(c => c[0].toLowerCase().includes(q)).map(deComando);
  $("#paletaNada").hidden = !!filtrados.length;
  if (!filtrados.length) filtrados = COMANDOS.filter(c => /^Algo no funciona/.test(c[0])).map(deComando);
  pSel = Math.min(pSel, Math.max(0, filtrados.length - 1));
  const negrita = t => { const i = q ? t.toLowerCase().indexOf(q) : -1; return i < 0 ? esc(t) : esc(t.slice(0, i)) + `<b>${esc(t.slice(i, i + q.length))}</b>` + esc(t.slice(i + q.length)); };
  $("#paletaLista").innerHTML = filtrados.map((r, i) => `<li id="pal-${i}" role="option" data-i="${i}"><div>${negrita(r.t)}${r.juego ? ` <span data-no-traducir>· ${esc(r.juego)}</span>` : ""}${r.d ? `<small>${esc(r.d)}</small>` : ""}</div><i>↵</i></li>`).join("");
  $$("#paletaLista li").forEach(li => li.onclick = () => ejecutar(+li.dataset.i));
  marcarPaleta();
}
function marcarPaleta() {
  $$("#paletaLista li").forEach((li, i) => { li.classList.toggle("sel", i === pSel); li.setAttribute("aria-selected", String(i === pSel)); });
  $("#paletaTxt").setAttribute("aria-activedescendant", filtrados.length ? "pal-" + pSel : "");
  $(`#pal-${pSel}`)?.scrollIntoView({ block: "nearest" });
}
function abrirPaleta() { $("#paleta").classList.add("abierta"); $("#paletaTxt").setAttribute("aria-expanded", "true"); $("#paletaTxt").value = ""; pSel = 0; pintarPaleta(); $("#paletaTxt").focus(); }
const cerrarPaleta = () => { $("#paleta").classList.remove("abierta"); $("#paletaTxt").setAttribute("aria-expanded", "false"); };
function ejecutar(i) {
  const r = filtrados[i];
  if (r?.ejemplo) { $("#paletaTxt").value = r.t; pSel = 0; pintarPaleta(); return $("#paletaTxt").focus(); }
  cerrarPaleta(); r?.f();
}
$("#abrirPaleta").onclick = abrirPaleta;
$("#paleta").onclick = e => { if (e.target.id === "paleta") cerrarPaleta(); };
$("#paletaTxt").oninput = () => { pSel = 0; pintarPaleta(); };
document.addEventListener("keydown", e => {
  if (window.RexEscritorio ? RexEscritorio.es(e, "at.paleta") : e.ctrlKey && e.key.toLowerCase() === "k") { e.preventDefault(); abrirPaleta(); }
  if (e.ctrlKey && !e.shiftKey && !e.altKey && /^[1-9]$/.test(e.key)) { const b = $$("#menu .nav-item")[+e.key - 1]; if (b) { e.preventDefault(); b.click(); } }
  if (!$("#paleta").classList.contains("abierta")) return;
  if (e.key === "Escape") cerrarPaleta();
  if (e.key === "ArrowDown") { e.preventDefault(); pSel = Math.min(pSel + 1, filtrados.length - 1); marcarPaleta(); }
  if (e.key === "ArrowUp") { e.preventDefault(); pSel = Math.max(pSel - 1, 0); marcarPaleta(); }
  // preventDefault: si no, el mismo Enter pulsa el botón que recibe el foco. Componiendo en japonés o chino, Enter solo confirma letras.
  if (e.key === "Enter" && !e.isComposing) { e.preventDefault(); ejecutar(pSel); }
});

/* ---------- fondos animados por estilo (se pausan si la ventana no se ve) ----------
   Neón: cintas de luz que ondulan + partículas bokeh + anillo que respira.
   Pop: estrellas que giran y titilan + líneas de velocidad + pincelada que se pinta.
   Suave: estrellas en el cielo + estrellas fugaces + nubes lentas + luna que brilla.
   Todo sigue un poco al ratón (paralaje). */
const cv = $("#estrellas"), cx = cv.getContext("2d");
let W = 0, H = 0, particulas = [], rayos = [], fugaces = [], nubes = [];
const raton = { x: .5, y: .5, sx: .5, sy: .5 };
addEventListener("mousemove", e => { raton.x = e.clientX / innerWidth; raton.y = e.clientY / innerHeight; });
const azar = (a, b) => a + Math.random() * (b - a);

function tamano() {
  const dpr = Math.min(devicePixelRatio || 1, 2);
  W = innerWidth; H = innerHeight;
  cv.width = W * dpr; cv.height = H * dpr; cx.setTransform(dpr, 0, 0, dpr, 0, 0);
  particulas = Array.from({ length: 110 }, () => ({
    x: azar(0, W), y: azar(0, H), r: azar(.3, 1.7), v: azar(.03, .2), f: azar(0, 6),
    giro: azar(-.01, .01), a: azar(0, 6), capa: azar(.2, 1),
  }));
  nubes = Array.from({ length: 5 }, (_, i) => ({ x: azar(0, W), y: azar(40, H * .45), w: azar(120, 240), v: azar(.05, .15), o: azar(.08, .18) }));
}
function estrella5(x, y, r, ang = 0) {
  cx.beginPath();
  for (let i = 0; i < 10; i++) {
    const a = ang + Math.PI / 5 * i - Math.PI / 2, d = i % 2 ? r * .45 : r;
    cx[i ? "lineTo" : "moveTo"](x + Math.cos(a) * d, y + Math.sin(a) * d);
  }
  cx.closePath();
}
function reloj() {
  const a = new Date();
  const l = document.documentElement.lang || "es";
  $("#hora").textContent = a.toLocaleTimeString(l, { hour: "2-digit", minute: "2-digit" });
  $("#fecha").textContent = a.toLocaleDateString(l, { weekday: "long", day: "numeric", month: "long" });
}
reloj(); setInterval(reloj, 10000);

/* Neón: las cintas del SVG se recalculan para ondular suavemente. */
const cintas = $$(".deco-neon path");
function onda(t, fase, base) {
  const y = k => base + Math.sin(t / 2600 + fase + k) * 70;
  return `M-60 ${y(0)} C 300 ${y(1) - 60}, 460 ${y(2) - 380}, 800 ${y(3) - 300} S 1280 ${y(4) - 40}, 1660 ${y(5) - 520}`;
}
function fondoNeon(t) {
  cintas.forEach((p, i) => p.setAttribute("d", onda(t, i * 1.7, 780 + i * 50)));
  for (const s of particulas) {
    s.y -= s.v * s.capa; s.x += Math.sin(t / 3000 + s.f) * .08;
    if (s.y < -10) { s.y = H + 10; s.x = azar(0, W); }
    const px = s.x + (raton.sx - .5) * 30 * s.capa, py = s.y + (raton.sy - .5) * 30 * s.capa;
    const brillo = .2 + .4 * Math.sin(t / 900 + s.f) ** 2;
    if (s.capa > .85) { // bokeh: círculos grandes y difusos
      const g = cx.createRadialGradient(px, py, 0, px, py, s.r * 9);
      g.addColorStop(0, `rgba(196,140,255,${brillo * .35})`); g.addColorStop(1, "rgba(196,140,255,0)");
      cx.fillStyle = g; cx.beginPath(); cx.arc(px, py, s.r * 9, 0, 7); cx.fill();
    } else {
      cx.fillStyle = `rgba(210,190,255,${brillo})`; cx.beginPath(); cx.arc(px, py, s.r, 0, 7); cx.fill();
    }
  }
}
function fondoPop(t) {
  for (const s of particulas) {
    s.a += s.giro * .3; s.x -= s.v * .35 * s.capa;
    if (s.x < -10) { s.x = W + 10; s.y = azar(0, H); }
    const px = s.x + (raton.sx - .5) * 24 * s.capa, py = s.y + (raton.sy - .5) * 24 * s.capa;
    const k = Math.sin(t / 2200 + s.f) ** 2;
    cx.fillStyle = s.capa > .9 ? `rgba(255,10,138,${.25 + .5 * k})` : `rgba(255,255,255,${.12 + .35 * k})`;
    estrella5(px, py, s.r * (3 + 2 * k), s.a); cx.fill();
  }
  // líneas de velocidad que cruzan de vez en cuando
  if (Math.random() < .006) rayos.push({ x: W + 50, y: azar(0, H), l: azar(160, 380), v: azar(7, 11), g: azar(1, 3) });
  cx.lineCap = "round";
  rayos = rayos.filter(r => (r.x -= r.v) > -r.l - 50);
  for (const r of rayos) {
    const grad = cx.createLinearGradient(r.x, r.y, r.x + r.l, r.y - r.l * .18);
    grad.addColorStop(0, "rgba(255,10,138,.85)"); grad.addColorStop(1, "rgba(255,10,138,0)");
    cx.strokeStyle = grad; cx.lineWidth = r.g;
    cx.beginPath(); cx.moveTo(r.x, r.y); cx.lineTo(r.x + r.l, r.y - r.l * .18); cx.stroke();
  }
}
function fondoSuave(t) {
  const x0 = W * .66; // el cielo ocupa el tercio derecho
  for (const s of particulas) {
    if (s.x < x0 + 30 || s.y > H - 110) continue;
    const k = Math.sin(t / 4200 + s.f) ** 2; // titileo lento y suave
    cx.fillStyle = `rgba(255,250,220,${.45 + .3 * k})`;
    if (s.capa > .93) { estrella5(s.x, s.y, 2.6 + .8 * k, 0); cx.fill(); }
    else { cx.beginPath(); cx.arc(s.x, s.y, s.r * .9, 0, 7); cx.fill(); }
  }
  for (const n of nubes) { // nubes muy suaves
    n.x += n.v; if (n.x - n.w > W) n.x = x0 - n.w;
    if (n.x + n.w < x0) continue;
    cx.save(); cx.beginPath(); cx.rect(x0, 0, W - x0, H); cx.clip();
    cx.fillStyle = `rgba(255,255,255,${n.o})`;
    cx.beginPath(); cx.ellipse(n.x, n.y, n.w, n.w * .22, 0, 0, 7); cx.fill();
    cx.beginPath(); cx.ellipse(n.x + n.w * .3, n.y - n.w * .12, n.w * .5, n.w * .2, 0, 0, 7); cx.fill();
    cx.restore();
  }
  if (Math.random() < .0015) fugaces.push({ x: azar(x0 + 80, W), y: azar(20, H * .35), v: 0 });
  fugaces = fugaces.filter(f => (f.v += 1) < 45);
  for (const f of fugaces) {
    const x = f.x - f.v * 7, y = f.y + f.v * 3.5, a = 1 - f.v / 45;
    const grad = cx.createLinearGradient(x, y, x + 70, y - 35);
    grad.addColorStop(0, `rgba(255,250,220,${a})`); grad.addColorStop(1, "rgba(255,250,220,0)");
    cx.strokeStyle = grad; cx.lineWidth = 2; cx.beginPath(); cx.moveTo(x, y); cx.lineTo(x + 70, y - 35); cx.stroke();
  }
}
/* ===================== ESCENAS ESPECIALES =====================
   Se dibujan una vez en lienzos ocultos (lo caro) y cada cuadro solo se
   mueven, giran o parpadean (lo barato), para no gastar GPU de la IA. */
const lienzo = (w, h) => { const c = document.createElement("canvas"); c.width = w; c.height = h; return c; };
let ojo = null, agujero = null;

/* ---- Ojo de hilos de luz: sigue al ratón, la pupila respira y parpadea ---- */
function crearOjo() {
  const S = Math.min(W, H) * .44, cxo = W * .7, cyo = H * .52;
  const fondo = lienzo(W, H), g = fondo.getContext("2d");
  g.globalCompositeOperation = "lighter"; g.lineCap = "round";
  g.shadowColor = "#ff2a10"; g.shadowBlur = 6;
  const hilo = (x1, y1, qx, qy, x2, y2, a, w) => {
    g.strokeStyle = `rgba(255,${60 + Math.random() * 70 | 0},${20 + Math.random() * 30 | 0},${a})`;
    g.lineWidth = w; g.beginPath(); g.moveTo(x1, y1); g.quadraticCurveTo(qx, qy, x2, y2); g.stroke();
  };
  const hs = S * .46, hi = S * .34; // altura del párpado de arriba y de abajo
  for (let i = 0; i < 230; i++) { // párpado superior y pliegues
    const d = Math.pow(Math.random(), 1.8) * S * .75, j = azar(-.25, .25);
    hilo(cxo - S * azar(1.02, 1.35), cyo + azar(-8, 14), cxo + S * j, cyo - (hs + d) * 2,
      cxo + S * azar(1, 1.4), cyo - azar(0, 30) - d * .3, azar(.08, .5) * (1 - d / S), azar(.4, 1.4));
  }
  for (let i = 0; i < 160; i++) { // párpado inferior
    const d = Math.pow(Math.random(), 1.8) * S * .6, j = azar(-.2, .3);
    hilo(cxo - S * azar(.98, 1.25), cyo + azar(-4, 10), cxo + S * j, cyo + (hi + d) * 2,
      cxo + S * azar(.95, 1.3), cyo + azar(-6, 20), azar(.06, .4) * (1 - d / S), azar(.4, 1.2));
  }
  for (let i = 0; i < 120; i++) { // pestañas
    const u = azar(-.9, .9), x = cxo + S * u, y = cyo - hs * 2 * (1 - u * u) * .5;
    hilo(x, y, x + S * azar(.05, .2), y - S * azar(.12, .3), x + S * azar(.12, .35), y - S * azar(.1, .4), azar(.15, .55), azar(.5, 1.1));
  }
  // iris: fibras radiales en un lienzo aparte para poder moverlo
  const Ri = S * .36, tam = Ri * 2 + 40, iris = lienzo(tam, tam), gi = iris.getContext("2d"), c0 = tam / 2;
  gi.globalCompositeOperation = "lighter"; gi.shadowColor = "#ff3010"; gi.shadowBlur = 5; gi.lineCap = "round";
  const base = gi.createRadialGradient(c0, c0, Ri * .2, c0, c0, Ri);
  base.addColorStop(0, "rgba(120,10,4,.9)"); base.addColorStop(.7, "rgba(70,6,2,.6)"); base.addColorStop(1, "rgba(0,0,0,0)");
  gi.fillStyle = base; gi.beginPath(); gi.arc(c0, c0, Ri, 0, 7); gi.fill();
  for (let i = 0; i < 520; i++) {
    const a = azar(0, 7), r1 = Ri * azar(.2, .32), r2 = Ri * azar(.7, 1), dob = azar(-.35, .35);
    gi.strokeStyle = `rgba(255,${80 + Math.random() * 90 | 0},${30 + Math.random() * 40 | 0},${azar(.1, .45)})`;
    gi.lineWidth = azar(.4, 1.3); gi.beginPath();
    gi.moveTo(c0 + Math.cos(a) * r1, c0 + Math.sin(a) * r1);
    gi.quadraticCurveTo(c0 + Math.cos(a + dob) * (r1 + r2) / 2, c0 + Math.sin(a + dob) * (r1 + r2) / 2, c0 + Math.cos(a + dob * .4) * r2, c0 + Math.sin(a + dob * .4) * r2);
    gi.stroke();
  }
  gi.strokeStyle = "rgba(255,120,60,.7)"; gi.lineWidth = 2; gi.beginPath(); gi.arc(c0, c0, Ri * .98, 0, 7); gi.stroke();
  ojo = { S, cxo, cyo, hs, hi, Ri, fondo, iris, tam, proximo: performance.now() + 3000, parpado: 0 };
}
function forma(g, o) { // contorno de almendra del ojo
  g.beginPath(); g.moveTo(o.cxo - o.S, o.cyo);
  g.quadraticCurveTo(o.cxo, o.cyo - o.hs * 2, o.cxo + o.S, o.cyo);
  g.quadraticCurveTo(o.cxo, o.cyo + o.hi * 2, o.cxo - o.S, o.cyo); g.closePath();
}
function escenaOjo(t) {
  if (!ojo) crearOjo();
  const o = ojo;
  // parpadeo cada 5–9 s, dura ~280 ms
  if (t > o.proximo) { o.inicio = t; o.proximo = t + azar(5000, 9000); }
  const p = o.inicio ? Math.min(1, (t - o.inicio) / 280) : 1, cierre = p < 1 ? Math.sin(p * Math.PI) : 0;
  const vig = cx.createRadialGradient(o.cxo, o.cyo, o.S * .2, o.cxo, o.cyo, o.S * 1.8);
  vig.addColorStop(0, "rgba(90,8,4,.35)"); vig.addColorStop(1, "rgba(0,0,0,0)");
  cx.fillStyle = vig; cx.fillRect(0, 0, W, H);
  cx.save();
  cx.translate(0, o.cyo); cx.scale(1, 1 - cierre * .93); cx.translate(0, -o.cyo);
  cx.globalAlpha = .9 + .1 * Math.sin(t / 1800);
  cx.drawImage(o.fondo, 0, 0, W, H);
  cx.globalAlpha = 1;
  forma(cx, o); cx.save(); cx.clip();
  const mx = (raton.sx - .5) * o.S * .35, my = (raton.sy - .5) * o.S * .18;
  const ix = o.cxo + mx, iy = o.cyo + my;
  cx.translate(ix, iy); cx.rotate(Math.sin(t / 6000) * .05);
  cx.globalCompositeOperation = "lighter"; cx.drawImage(o.iris, -o.tam / 2, -o.tam / 2);
  cx.globalCompositeOperation = "source-over";
  const rp = o.Ri * (.27 + .04 * Math.sin(t / 2300)); // la pupila respira
  const pu = cx.createRadialGradient(0, 0, rp * .7, 0, 0, rp * 1.15);
  pu.addColorStop(0, "#000"); pu.addColorStop(1, "rgba(0,0,0,0)");
  cx.fillStyle = pu; cx.beginPath(); cx.arc(0, 0, rp * 1.15, 0, 7); cx.fill();
  cx.fillStyle = "rgba(255,220,200,.5)"; cx.beginPath(); cx.arc(-rp * .45, -rp * .5, rp * .13, 0, 7); cx.fill(); // brillo
  cx.restore(); cx.restore();
}

/* ---- Agujero negro con disco de acreción y anillo de luz desviada ---- */
function crearAgujero() {
  const R = Math.min(W, H) * .14, cxa = W * .72, cya = H * .56;
  const disco = Array.from({ length: 2200 }, () => {
    const r = R * (1.7 + Math.pow(Math.random(), 1.6) * 2.8);
    return { r, a: azar(0, 7), v: .0009 * Math.pow(R * 1.7 / r, 1.5), t: azar(.6, 1.8) };
  });
  const anillo = Array.from({ length: 700 }, () => ({ r: R * azar(1.12, 1.6), a: azar(0, 7), v: azar(.0006, .0012), t: azar(.5, 1.4) }));
  const fijas = Array.from({ length: 160 }, () => ({ x: azar(0, W), y: azar(0, H), r: azar(.3, 1.2), f: azar(0, 6) }));
  agujero = { R, cxa, cya, disco, anillo, fijas };
}
function puntoDisco(g, x, y, brillo, tam) {
  const b = Math.min(1, brillo);
  g.fillStyle = `rgba(255,${170 + 80 * b | 0},${90 + 140 * b * b | 0},${.12 + .5 * b})`;
  g.fillRect(x, y, tam, tam * .6);
}
function escenaAgujero(t, dt) {
  if (!agujero) crearAgujero();
  const A = agujero, { R } = A;
  const cxa = A.cxa + (raton.sx - .5) * -20, cya = A.cya + (raton.sy - .5) * -12;
  for (const s of A.fijas) { // estrellas lejanas, desviadas cerca del agujero
    const dx = s.x - cxa, dy = s.y - cya, d2 = dx * dx + dy * dy, k = 1 + (R * R * 1.4) / Math.max(d2, R * R);
    cx.fillStyle = `rgba(230,220,255,${.25 + .25 * Math.sin(t / 3000 + s.f) ** 2})`;
    cx.fillRect(cxa + dx * k, cya + dy * k, s.r, s.r);
  }
  const halo = cx.createRadialGradient(cxa, cya, R, cxa, cya, R * 6);
  halo.addColorStop(0, "rgba(255,150,60,.22)"); halo.addColorStop(1, "rgba(0,0,0,0)");
  cx.fillStyle = halo; cx.fillRect(0, 0, W, H);
  cx.globalCompositeOperation = "lighter";
  const inclinacion = .11;
  const dibujaDisco = delante => {
    for (const p of A.disco) {
      if (delante !== (Math.sin(p.a) > 0)) continue;
      const x = cxa + Math.cos(p.a) * p.r, y = cya + Math.sin(p.a) * p.r * inclinacion;
      const doppler = 1 + .7 * Math.cos(p.a + .4); // el lado que se acerca brilla más
      puntoDisco(cx, x, y, p.t * doppler * (R * 2.2 / p.r), 2.2);
    }
  };
  const resplandor = (mitad) => { // brillo continuo del disco (mitad: -1 atrás, 1 delante)
    cx.save(); cx.beginPath();
    cx.rect(0, mitad < 0 ? 0 : cya, W, mitad < 0 ? cya : H - cya); cx.clip();
    cx.globalAlpha = mitad < 0 ? 1 : .45;
    cx.translate(cxa, cya); cx.scale(1, inclinacion);
    const g = cx.createRadialGradient(0, 0, R * 1.5, 0, 0, R * 4.8);
    g.addColorStop(0, "rgba(255,200,120,.55)"); g.addColorStop(.35, "rgba(255,130,50,.3)"); g.addColorStop(1, "rgba(120,30,0,0)");
    cx.fillStyle = g; cx.beginPath(); cx.arc(0, 0, R * 4.8, 0, 7); cx.fill(); cx.restore();
  };
  for (const p of A.disco) p.a += p.v * dt;
  resplandor(-1);
  dibujaDisco(false);
  const lente = cx.createRadialGradient(cxa, cya, R * 1.05, cxa, cya, R * 2);
  lente.addColorStop(0, "rgba(255,210,140,.5)"); lente.addColorStop(.4, "rgba(255,140,60,.18)"); lente.addColorStop(1, "rgba(0,0,0,0)");
  cx.fillStyle = lente; cx.beginPath(); cx.arc(cxa, cya, R * 2, 0, 7); cx.fill();
  for (const p of A.anillo) { // luz del disco de atrás, curvada sobre y bajo el agujero
    p.a += p.v * dt;
    puntoDisco(cx, cxa + Math.cos(p.a) * p.r, cya + Math.sin(p.a) * p.r * .92, p.t * (1 + .5 * Math.cos(p.a)) * .8, 1.4);
  }
  cx.globalCompositeOperation = "source-over";
  const sombra = cx.createRadialGradient(cxa, cya, R * .9, cxa, cya, R * 1.08);
  sombra.addColorStop(0, "#000"); sombra.addColorStop(1, "rgba(0,0,0,0)");
  cx.fillStyle = sombra; cx.beginPath(); cx.arc(cxa, cya, R * 1.08, 0, 7); cx.fill();
  cx.globalCompositeOperation = "lighter";
  cx.strokeStyle = `rgba(255,225,170,${.55 + .15 * Math.sin(t / 1500)})`; cx.lineWidth = 1.6; cx.shadowColor = "#ffb060"; cx.shadowBlur = 12;
  cx.beginPath(); cx.arc(cxa, cya, R * 1.1, 0, 7); cx.stroke(); cx.shadowBlur = 0; // anillo de fotones
  resplandor(1);
  dibujaDisco(true);
  cx.globalCompositeOperation = "source-over";
}
const ESCENAS = { ojo: escenaOjo, agujero: escenaAgujero };

const FONDOS = { neon: fondoNeon, pop: fondoPop, suave: fondoSuave };
let ultimo = 0, enFoco = true;
addEventListener("blur", () => enFoco = false);
addEventListener("focus", () => enFoco = true);
function dibujar(t) {
  requestAnimationFrame(dibujar);
  // Sin animar si la ventana no está a la vista, si estás jugando o si la IA local está traduciendo:
  // en una gráfica integrada, la GPU y la RAM son las mismas que usa el juego.
  if (window.REX_FONDO || document.hidden || !enFoco || jugando.size || (trCorriendo && prov === "ollama") || !PREF.fondo || !PREF.anim) return;
  if (t - ultimo < 1000 / 30) return; // 30 cuadros/s bastan para un fondo
  const dt = Math.min(60, t - (ultimo || t)); // ms desde el cuadro anterior
  ultimo = t;
  raton.sx += (raton.x - raton.sx) * .05; raton.sy += (raton.y - raton.sy) * .05;
  $("#fondo").style.setProperty("--px", (raton.sx - .5).toFixed(3));
  $("#fondo").style.setProperty("--py", (raton.sy - .5).toFixed(3));
  cx.clearRect(0, 0, W, H);
  (ESCENAS[PREF.escena] || FONDOS[PREF.tema])(t, dt);
}
addEventListener("resize", () => { tamano(); ojo = agujero = null; moverIndicador(); moverSegmento(); });

/* ---------- arranque ---------- */
tamano(); requestAnimationFrame(dibujar);
$("#trOrigen").value = TR_PREF.origen; $("#trDestino").value = TR_PREF.destino;
aplicarPref(); elegirProv(TR_PREF.prov); comprobarOllama(); window.REX_cargaBib = cargarBiblioteca();
new ResizeObserver(moverSegmento).observe($("#proveedores"));
