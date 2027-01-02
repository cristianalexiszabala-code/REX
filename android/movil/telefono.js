// REX móvil · juegos DENTRO del teléfono (solo en la app Android).
// Importar un .zip, jugar en un visor a pantalla completa, guardar partidas como en el PC,
// traducir y "poner en el juego" la traducción (con copia del original) y menú de trucos.
// Firmado: CAZU
"use strict";
(() => {
  const R = window.REX;
  if (!R || !R.TAURI) return; // en el navegador (servido por el PC) no hay juegos locales
  const { $, $$, esc, ir, aviso, hoja } = R;
  const T = R.TAURI;
  const inv = (c, a) => T.core.invoke(c, a).then(r => { window.REX_LOGROS?.hecho(c); return r; });
  const escuchar = (ev, f) => T.event.listen(ev, e => f(e.payload));

  $("#btnVolverLocal").onclick = () => (R.hayPC() ? entrar("telefono") : R.entrarLocal());

  /* ---------------- lista ---------------- */
  let LOCALES = [];
  const MOTOR = { "rpgmaker-mz": "RPG Maker MZ", "rpgmaker-mv": "RPG Maker MV", "rpgmaker-2k": "RPG Maker 2000/2003", "rpgmaker-xp": "RPG Maker XP", "rpgmaker-vx": "RPG Maker VX", "rpgmaker-vxace": "RPG Maker VX Ace", tyrano: "TyranoBuilder", renpy: "Ren'Py", kirikiri: "Kirikiri", alicesoft: "AliceSoft", html: "HTML", unity: "Unity (Windows)" };
  const mb = b => (b > 1e9 ? (b / 1e9).toFixed(1).replace(".", ",") + " GB" : Math.round(b / 1e6) + " MB");
  // Color de la insignia por familia de motor (lo pone app.css).
  const familia = m => (/^rpgmaker-/.test(m) ? "rpg" : /^[a-z]+$/.test(m) ? m : "html");
  function tarjeta(j, sigue) {
    const motor = esc(MOTOR[j.motor] || j.motor);
    // El fondo (la pantalla de título) va detrás; la portada nunca se pisa.
    const fondo = j.fondo ? `<img class="lcFondo" src="${esc(j.fondo)}" alt="" loading="lazy" decoding="async">` : "";
    const ico = `${fondo}<span class="ico">${j.portada ? `<img src="${esc(j.portada)}" alt="" loading="lazy" decoding="async">` : j.fondo ? "" : esc(j.nombre.slice(0, 2).toUpperCase())}</span>`;
    const abre = `<div class="local${sigue ? " lcSigue" : ""}${j.fondo ? " conFondo" : ""}" data-id="${esc(j.id)}" data-fam="${familia(j.motor)}" role="button" tabindex="0">`;
    const jugarBtn = `<button class="jugar" data-jugar="${esc(j.id)}" aria-label="Jugar">${sigue ? "▶ Jugar" : "▶"}</button>`;
    return sigue
      ? `${abre}${ico}<span class="lcInfo"><span class="lcEtq">Sigue jugando</span><b>${esc(j.nombre)}</b><em class="lcMotor">${motor}</em><small>${mb(j.bytes)}</small>${jugarBtn}</span></div>`
      : `${abre}${ico}<em class="lcMotor">${motor}</em><span class="lcInfo"><b>${esc(j.nombre)}</b><small>${mb(j.bytes)}</small></span>${jugarBtn}</div>`;
  }
  async function cargar() {
    try { LOCALES = await inv("juegos_lista"); } catch (e) { return aviso(String(e), true); }
    const orden = [...LOCALES].sort((a, b) => (b.ultima_vez || 0) - (a.ultima_vez || 0) || (b.agregado || 0) - (a.agregado || 0));
    const sigue = orden[0]?.ultima_vez ? orden.shift() : null;
    $("#locales").innerHTML = LOCALES.length
      ? `<h2 class="lcTit">Mis juegos <span class="lcNum">${LOCALES.length} · ${mb(LOCALES.reduce((t, j) => t + j.bytes, 0))}</span><button class="b lcMas" data-mas>＋ Agregar</button></h2>${sigue ? tarjeta(sigue, true) : ""}${orden.map(j => tarjeta(j)).join("")}<button class="lcNueva" data-mas><span><i aria-hidden="true">＋</i>Agregar juego</span></button>`
      : `<div class="tarjeta lcVacio"><span aria-hidden="true">🎮</span><b>Aún no hay juegos en el teléfono.</b><p class="ayuda">Toca «Agregar juego» y elige el que descargaste.</p><button class="b primario" data-mas>＋ Agregar juego</button></div>`;
    iconosSolos();
  }
  // Portada vertical: llena la tarjeta. Icono cuadrado (casi todas): queda centrado, sin estirar.
  $("#locales").addEventListener("load", e => {
    const i = e.target;
    if (i.tagName === "IMG" && i.className !== "lcFondo") i.parentElement.classList.toggle("alta", i.naturalHeight > i.naturalWidth * 1.15);
  }, true);

  /* ---------------- nombre y portada (los elige el jugador) ---------------- */
  // Achica una imagen para guardarla junto al juego: el icono del juego, a un cuadrado de 256 px
  // (recorta el centro); la que elige la persona (`entera`), sin recortar y a 384 px de lado largo.
  // La copia grande de la ficha (rex-ficha.js) usa lo mismo con otro `lado` y `tope`. Nunca agranda.
  async function achicar(bytes, entera, lado = 384, tope = 390000) {
    const bmp = await createImageBitmap(new Blob([bytes]));
    const corto = Math.min(bmp.width, bmp.height);
    const sw = entera ? bmp.width : corto, sh = entera ? bmp.height : corto;
    const k = entera ? Math.min(1, lado / Math.max(sw, sh)) : 256 / corto;
    const c = document.createElement("canvas"); c.width = Math.max(1, Math.round(sw * k)); c.height = Math.max(1, Math.round(sh * k));
    c.getContext("2d").drawImage(bmp, (bmp.width - sw) / 2, (bmp.height - sh) / 2, sw, sh, 0, 0, c.width, c.height);
    bmp.close?.();
    // juego_portada (juegos.rs) rechaza desde 400 000 letras: si no cabe, baja la calidad.
    let d = "";
    for (const q of [0.85, 0.7, 0.5, 0.3]) {
      d = c.toDataURL("image/webp", q);
      if (!d.startsWith("data:image/webp")) d = c.toDataURL("image/jpeg", q);
      if (d.length < tope) break;
    }
    return d;
  }
  /* Portada y fondo automáticos, sacados del propio juego: una vez por juego, de uno en uno y sin
     jugar a la vez. Si la persona los quita, no vuelven. */
  let sacando = false;
  const fallados = new Set();
  const marca = (tipo, id) => localStorage.getItem(`rex.${tipo}.${id}`);
  const marcar = (tipo, id) => localStorage.setItem(`rex.${tipo}.${id}`, "1");
  const faltaArte = j => !fallados.has(j.id) && ((!j.fondo && !marca("fon", j.id)) || (!j.portada && !j.fondo && !marca("ico", j.id)));
  const actual = id => LOCALES.find(x => x.id === id);
  async function iconosSolos() {
    if (sacando) return;
    sacando = true;
    try {
      let j;
      while (!enJuego && (j = LOCALES.find(faltaArte))) {
        await arteDe(j.id);
        await new Promise(r => setTimeout(r, 0));
      }
    } finally { sacando = false; }
  }
  async function arteDe(id) {
    const antes = actual(id);
    if (!antes.fondo && !marca("fon", id)) {
      marcar("fon", id);
      let datos = null, original = null;
      try { datos = await achicar(original = await inv("juego_titulo", { id }), true); } catch { } // no trae, o la imagen es rara
      if (datos) {
        try {
          await inv("juego_fondo", { id, datos });
          if (actual(id)) { actual(id).fondo = datos; repintar(id); }
          await window.REX_FICHA.ponerGrande(`j:${id}:f`, original);
        } catch { localStorage.removeItem("rex.fon." + id); fallados.add(id); return; }
      }
    }
    const j = actual(id);
    if (!j || j.portada || j.fondo || marca("ico", id)) return;
    marcar("ico", id);
    try {
      const original = await inv("juego_icono", { id }), datos = await achicar(original);
      if (!actual(id) || actual(id).portada) return; // mientras tanto la persona puso la suya
      await inv("juego_portada", { id, datos });
      if (actual(id)) { actual(id).portada = datos; repintar(id); }
      await window.REX_FICHA.ponerGrande(`j:${id}:p`, original);
    } catch { }
  }
  // Solo la tarjeta de ese juego: la lista no se vuelve a pintar entera.
  function repintar(id) {
    const el = $$("#locales .local").find(e => e.dataset.id === id), j = actual(id);
    if (!el || !j) return;
    const t = document.createElement("template");
    t.innerHTML = tarjeta(j, el.classList.contains("lcSigue"));
    el.replaceWith(t.content);
  }
  async function elegirPortada(j) {
    let ruta;
    try { ruta = await inv("plugin:dialog|open", { options: { multiple: false, directory: false, filters: [{ name: "Imagen", extensions: ["png", "jpg", "jpeg", "webp", "gif", "bmp"] }] } }); }
    catch (e) { return aviso(String(e), true); }
    if (!ruta) return;
    try {
      const original = await inv("imagen_leer", { ruta: typeof ruta === "string" ? ruta : ruta.path });
      await inv("juego_portada", { id: j.id, datos: await achicar(original, true) });
      await window.REX_FICHA.ponerGrande(`j:${j.id}:p`, original);
      aviso("Portada lista"); cargar();
    } catch (e) { aviso("No pude usar esa imagen: " + String(e), true); }
  }
  function cambiarNombre(j) {
    let nuevo = j.nombre;
    hoja(`<h2>Cambiar nombre</h2>
      <input id="nuevoNombre" maxlength="80" value="${esc(j.nombre)}" style="width:100%;font-size:16px;padding:12px;border-radius:12px">
      <button class="b primario ancho" data-a="guardar">Guardar</button>
      ${j.nombre_original ? `<button class="b ancho" data-a="original">↩ Volver a «${esc(j.nombre_original)}»</button>` : ""}`, async a => {
      if (a !== "guardar" && a !== "original") return;
      try { await inv("juego_renombrar", { id: j.id, nombre: a === "original" ? "" : nuevo }); aviso("Nombre cambiado"); cargar(); }
      catch (e) { aviso(String(e), true); }
    });
    const i = $("#nuevoNombre"); i.oninput = () => nuevo = i.value; i.focus(); i.select();
    i.onkeydown = e => { if (e.key === "Enter") i.closest("dialog").querySelector('[data-a="guardar"]').click(); };
  }
  function agregar() {
    if ($("#btnImportar").disabled) return aviso("Espera a que termine el juego que se está preparando");
    $("#btnImportar").click();
  }
  $("#locales").addEventListener("click", e => {
    if (e.target.closest("[data-mas]")) return agregar();
    const jg = e.target.closest("[data-jugar]");
    if (jg) return jugar(jg.dataset.jugar);
    const t = e.target.closest(".local"); if (!t) return;
    const j = LOCALES.find(x => x.id === t.dataset.id); if (j) opciones(j);
  });

  // Ahorro = 30 FPS · Equilibrado = 60 FPS (por defecto) · Máximo = lo que dé la pantalla.
  const MODOS = { ahorro: "🔋 Ahorro", equilibrado: "⚖️ Equilibrado", maximo: "🚀 Máximo" };
  const modoDe = id => localStorage.getItem("rex.modo." + id) || (localStorage.getItem("rex.ahorro") || (navigator.deviceMemory && navigator.deviceMemory <= 2) ? "ahorro" : "equilibrado");
  // El contador va dentro del juego (rex-shim.js). Es uno para todos los juegos.
  const verFps = () => localStorage.getItem("rex.fps") === "1";
  const ponerFps = si => { localStorage.setItem("rex.fps", si ? "1" : "0"); if (enJuego) alJuego({ op: "fps", si }); };
  const conFps = () => (verFps() ? "&fps=1" : "");
  const PARTIDAS = new Map(); // para que al reabrir la ficha no parpadee
  function opciones(j, antes) {
    const F = window.REX_FICHA;
    let bajado = 0; // la hoja ya está cerrada al elegir: se anota mientras se desliza
    const rpg = /^(rpgmaker-|tyrano|kirikiri|alicesoft)/.test(j.motor);
    hoja(`${F.cabeza({ img: j.portada, fondo: j.fondo, nombre: j.nombre, datos: [["Motor", MOTOR[j.motor] || j.motor], ["Peso", mb(j.bytes)], ["Partidas", String(PARTIDAS.get(j.id) ?? "")], ["Última vez", F.fecha(j.ultima_vez)], ["Agregado", F.fecha(j.agregado)]] })}
      <button class="b primario ancho" data-a="jugar">▶ Jugar</button>
      <div class="fcSinopsis"></div>
      ${j.motor === "unity" ? OPCIONES_UNITY : rpg ? '<button class="b ancho" data-a="traducir">🌐 Traducir</button>' : '<p class="ayuda">La traducción en el teléfono es para RPG Maker, TyranoBuilder, Kirikiri y AliceSoft. Si tradujiste el juego en el PC, pásalo ya traducido.</p>'}
      ${j.motor === "unity" ? "" : `<div class="dos"><button class="b" data-a="partidas">🔄 Partidas con el PC</button><button class="b" data-a="llevar">💻 Enviar al PC</button>
        <button class="b" data-a="trucos">⚡ Trucos</button><button class="b" data-a="carpeta">📁 Carpeta y ajustes</button></div>`}
      <div class="fila"><button class="b" data-a="nombre">✏️ Nombre</button><button class="b" data-a="portada">🖼 Portada</button>${j.portada ? '<button class="b" data-a="sinportada">Quitar portada</button>' : ""}${j.fondo ? '<button class="b" data-a="sinfondo">Quitar fondo</button>' : ""}</div>
      ${j.motor === "unity" ? "" : `<small>Velocidad (se nota en batería y calor)</small>
      <div class="fila">${Object.entries(MODOS).map(([k, n]) => `<button class="b${modoDe(j.id) === k ? " primario" : ""}" data-a="modo-${k}">${n}</button>`).join("")}</div>
      <button class="b ancho${verFps() ? " primario" : ""}" data-a="fps">${verFps() ? "✓ " : ""}📊 Ver FPS y temperatura mientras juego</button>`}
      ${RGSS(j.motor) ? '<button class="b ancho" data-a="rtp">🧩 Agregar RTP (si el juego lo pide)</button>' : ""}
      <button class="b peligro ancho" data-a="borrar">🗑 Borrar juego · ${mb(j.bytes)}</button>`, async a => {
      if (a.startsWith("modo-")) { localStorage.setItem("rex.modo." + j.id, a.slice(5)); aviso("Velocidad: " + MODOS[a.slice(5)]); return opciones(j, bajado); }
      if (a === "fps") { ponerFps(!verFps()); return opciones(j, bajado); }
      if (a === "jugar") jugar(j.id);
      if (a === "traducir") abrirTraductor(j);
      if (a === "ayudaunity") ayudaUnity();
      if (a === "rtp") agregarRTP();
      if (a === "partidas") window.REX_ENLACE.partidas(j);
      if (a === "llevar") window.REX_ENLACE.llevar(j);
      if (a === "carpeta") window.REX_ENLACE.carpeta(j);
      if (a === "trucos") { R.abrirPartidas({ ...j, local: true }); ir("guardados"); }
      if (a === "nombre") cambiarNombre(j);
      if (a === "portada") elegirPortada(j);
      if (a === "sinportada") { try { await inv("juego_portada", { id: j.id, datos: null }); await F.quitarGrande(`j:${j.id}:p`); cargar(); } catch (e) { aviso(String(e), true); } }
      if (a === "sinfondo") { marcar("fon", j.id); try { await inv("juego_fondo", { id: j.id, datos: null }); await F.quitarGrande(`j:${j.id}:f`); cargar(); } catch (e) { aviso(String(e), true); } }
      if (a === "borrar") borrarJuego(j);
    });
    const d = [...document.querySelectorAll("dialog.hoja")].pop();
    // Al cambiar la velocidad la ficha se vuelve a armar: sin animación y donde estaba.
    if (antes !== undefined) { d.style.animation = "none"; d.firstElementChild.scrollTop = bajado = antes; }
    d.firstElementChild.onscroll = e => (bajado = e.target.scrollTop);
    F.banner(d, "j:" + j.id, deAntes(j))();
    F.sinopsis(d.querySelector(".fcSinopsis"), { clave: "j:" + j.id, id: j.id, nombre: j.nombre, consola: "" });
    if (j.motor !== "unity") inv("juego_partidas", { id: j.id }).then(p => {
      if (!p?.sabe) return;
      PARTIDAS.set(j.id, p.cuantas);
      F.dato(d, "Partidas", String(p.cuantas));
    }).catch(() => {});
    if (j.motor === "unity") ponerOpcionesUnity(j);
  }

  // Juegos de antes de la copia grande: se saca del propio juego al abrir la ficha. El fondo siempre
  // es automático; la portada solo si al achicar el icono sale la misma (si la puso la persona, no).
  function deAntes(j) {
    const sigue = k => actual(j.id)?.[k] === j[k];
    return {
      f: j.fondo ? async () => { const b = await inv("juego_titulo", { id: j.id }); return sigue("fondo") ? b : null; } : null,
      p: j.portada ? async () => { const b = await inv("juego_icono", { id: j.id }); return (await achicar(b)) === j.portada && sigue("portada") ? b : null; } : null,
    };
  }

  /* ---------------- borrar ---------------- */
  // Hoja para borrar: en vez de «Cerrar» dice «Cancelar», y el foco cae ahí, nunca en el botón rojo.
  function hojaPeligro(html, alElegir) {
    hoja(html, alElegir);
    const d = [...document.querySelectorAll("dialog.hoja")].pop();
    const no = d.querySelector('[data-a="cerrar"]'); no.textContent = "Cancelar"; no.focus();
    return d;
  }
  async function borrarJuego(j) {
    let p = { sabe: false, cuantas: 0 };
    try { p = await inv("juego_partidas", { id: j.id }); } catch { }
    let tambien = false;
    const texto = j.motor === "unity" ? '<p class="ayuda">Se borran sus archivos de aquí. Si ya lo abriste, bórralo también en GameNative: allá queda su copia.</p>'
      : !p.sabe ? '<p class="ayuda">REX no puede guardar una copia de las partidas de este juego.</p>'
      : !p.cuantas ? '<p class="ayuda">Este juego no tiene partidas guardadas.</p>'
      : `<label class="marca"><input type="checkbox"><span>${p.cuantas === 1 ? "Borrar también mi partida" : `Borrar también mis ${p.cuantas} partidas`}</span></label>
        <p class="ayuda">Si no la marcas, REX las guarda y te las devuelve cuando agregues el juego otra vez.</p>`;
    const d = hojaPeligro(`<h2>¿Borrar «${esc(j.nombre)}»?</h2><p class="ayuda">Libera ${mb(j.bytes)} en tu celular.</p>${texto}
      <button class="b peligro ancho" data-a="si">Borrar juego</button>`, async a => {
      if (a !== "si") return;
      try {
        const n = await inv("juego_borrar", { id: j.id, partidas: tambien });
        window.REX_FICHA.borrarGrandes("j:" + j.id);
        aviso(`Borrado: liberaste ${mb(j.bytes)}` + (n > 0 ? `. ${n === 1 ? "Tu partida queda guardada." : `Tus ${n} partidas quedan guardadas.`}` : ""));
        cargar();
      } catch (e) { aviso(String(e), true); }
    });
    const c = d.querySelector('input[type="checkbox"]');
    if (c) c.onchange = () => (tambien = c.checked);
  }
  // Un juego que vuelve recupera las partidas que REX guardó al borrarlo. Si falla, no estorba.
  async function devolver(id) {
    try {
      const n = await inv("juego_devolver", { id });
      if (n > 0) aviso(n === 1 ? "Te devolví tu partida de antes." : `Te devolví tus ${n} partidas de antes.`);
    } catch { }
  }
  // Mantener pulsado una tarjeta abre sus opciones.
  $("#locales").addEventListener("contextmenu", e => {
    const t = e.target.closest(".local"); if (!t) return;
    e.preventDefault();
    const j = LOCALES.find(x => x.id === t.dataset.id);
    if (j && !document.querySelector("dialog[open]")) opciones(j);
  });

  /* ---------------- actualizar (cuando el usuario quiera) ----------------
     Mira las Releases de GitHub al abrir REX (y al volver, como mucho cada hora). Si hay un REX-android.apk
     más nuevo, pregunta una vez por apertura y deja la tarjeta y un punto en «Teléfono»; «Actualizar» abre la descarga en el navegador y Android lo instala
     encima (misma firma: se conservan juegos y partidas). Nunca se instala solo. */
  const REPO = "cristianalexiszabala-code/REX";
  const num = v => String(v).replace(/^v/, "").split(/[.-]/).slice(0, 3).map(n => parseInt(n, 10) || 0);
  const masNueva = (a, b) => { const x = num(a), y = num(b); for (let i = 0; i < 3; i++) if (x[i] !== y[i]) return x[i] > y[i]; return false; };
  let actUltima = 0, actPreguntada = "";
  // La ventana espera a que no haya juego ni otra ventana abierta.
  // La tabla «## Descargar» es para la página de GitHub; aquí sobra.
  const sinDescargas = t => String(t || "").replace(/## Descargar[\s\S]*?(?=\n## |$)/, "");
  function preguntarActualizar(rel, mia, conNotas) {
    if (!conNotas && actPreguntada === rel.tag_name) return;
    if (document.hidden || enJuego || document.querySelector("dialog[open]")) return conNotas ? undefined : setTimeout(() => preguntarActualizar(rel, mia), 2000);
    actPreguntada = rel.tag_name;
    const notas = sinDescargas(rel.body).replace(/[#*_`>]/g, "").trim() || "Esta versión no trae notas.";
    hoja(`<h2>¿Quieres actualizar REX?</h2><p class="ayuda">Hay una nueva versión: <b>${esc(rel.tag_name)}</b>. Tienes la ${esc(mia)}. Tus juegos y partidas se quedan como están.</p>
      <details class="actNov"${conNotas ? " open" : ""}><summary class="b ancho">Ver novedades</summary><div class="ayuda">${esc(notas)}</div></details>
      <button class="b primario ancho" data-a="si">⬇ Actualizar</button>`, a => { if (a === "si") $("#btnActualizar").click(); });
  }
  async function buscarActualizacion(aMano) {
    if (!aMano && Date.now() - actUltima < 3600e3) return;
    const btn = $("#btnBuscarAct");
    if (aMano) { if (btn.disabled) return; btn.disabled = true; aviso("Buscando versión nueva…"); }
    try {
      const version = await inv("plugin:app|version"), demo = await inv("es_demo").catch(() => false);
      const mia = version + (demo ? " de prueba" : "");
      // Un APK de prueba lleva el mismo número que la versión final: para él, esa final también es nueva.
      const esNueva = tag => masNueva(tag, version) || (demo && !masNueva(version, tag));
      // Varias versiones, no solo «latest»: recién publicada, una versión pasa unos minutos sin el APK
      // (GitHub lo está armando) y antes eso hacía decir «Tienes la última versión» aunque hubiera otra más nueva con APK.
      // Desde Rust (más tiempo y plan B por github.com): el fetch de aquí daba «time out» en algunos teléfonos.
      const datos = await inv("actualizacion_releases").catch(async e1 => {
        const r = await fetch(`https://api.github.com/repos/${REPO}/releases?per_page=5`, { headers: { Accept: "application/vnd.github+json" }, signal: AbortSignal.timeout(15000) }).catch(() => { throw e1; });
        if (!r.ok) throw r.status;
        return r.json();
      });
      actUltima = Date.now(); // solo si GitHub respondió
      // iPhone: no se instala desde aquí (se re-firma con Sideloadly/AltStore); se abre la página de la versión.
      const ios = /iPhone|iPad|iPod/.test(navigator.userAgent) || (navigator.platform === "MacIntel" && navigator.maxTouchPoints > 1);
      const tipo = ios ? /\.ipa$/i : /\.apk$/i;
      const lista = (datos || []).filter(x => !x.draft && !x.prerelease);
      const rel = lista.find(x => (x.assets || []).some(a => tipo.test(a.name))) || {};
      const armando = lista[0] && lista[0] !== rel && esNueva(lista[0].tag_name) ? lista[0].tag_name : "";
      const apk = (rel.assets || []).find(a => tipo.test(a.name));
      if (apk && ios) apk.browser_download_url = rel.html_url;
      if (!apk || !esNueva(rel.tag_name)) {
        if (aMano) aviso(armando ? `REX ${armando} se está preparando en GitHub. Prueba otra vez en unos minutos.` : `Tienes la última versión (${mia}).`);
        return;
      }
      $("#actTitulo").textContent = `REX ${rel.tag_name} ya está lista (tienes ${mia})`;
      $("#actNotas").textContent = sinDescargas(rel.body).replace(/[#*_`>]/g, "").trim().slice(0, 280);
      $("#tarjetaActualizar").hidden = false; $('#pestanas [data-ir="telefono"]').classList.add("hayAct");
      // Si no se puede abrir la descarga, abre la página de la versión; y si tampoco, dice el motivo.
      $("#btnActualizar").onclick = () => { aviso("Abriendo la descarga en el navegador…");
        inv("plugin:opener|open_url", { url: apk.browser_download_url })
          .catch(() => inv("plugin:opener|open_url", { url: rel.html_url }))
          .catch(e => aviso(`No pude abrir el navegador (${e}). Entra a github.com/cristianalexiszabala-code/REX/releases`, true)); };
      $("#btnActNov").onclick = () => preguntarActualizar(rel, mia, true);
      if (aMano) actPreguntada = "";
      preguntarActualizar(rel, mia);
    } catch (e) { if (aMano) aviso(`No pude revisar si hay versión nueva (${typeof e === "number" ? "GitHub respondió " + e : String(e).slice(0, 160) || "¿hay internet?"}).`, true); }
    finally { btn.disabled = false; }
  }
  R.buscarActualizacion = () => buscarActualizacion(true);
  $("#btnBuscarAct").onclick = () => buscarActualizacion(true);
  setTimeout(() => buscarActualizacion(false), 2500);
  document.addEventListener("visibilitychange", () => { if (!document.hidden && !enJuego) buscarActualizacion(false); });

  /* ---------------- importar ---------------- */
  // Porcentaje, cuánto falta y qué archivo va. `enMB`: los avances que vienen en bytes muestran también la velocidad.
  const falta = s => (s < 90 ? Math.max(1, Math.round(s)) + " s" : Math.round(s / 60) + " min");
  function contador(enMB) {
    let t0 = 0, h0 = 0;
    return a => {
      if (!t0 || a.hechos < h0) { t0 = Date.now(); h0 = a.hechos; }
      const s = (Date.now() - t0) / 1000, v = s > 2 ? (a.hechos - h0) / s : 0;
      return (a.total ? Math.min(100, Math.floor(100 * a.hechos / a.total)) + " %" : mb(a.hechos)) +
        (v > 0 && a.total > a.hechos ? " · faltan unos " + falta((a.total - a.hechos) / v) : "") + (enMB && v > 0 ? ` · ${(v / 1e6).toFixed(v < 1e7 ? 1 : 0)} MB/s` : "");
    };
  }
  const pintarAvance = (texto, a, cuenta) => {
    $("#impMsg").textContent = texto + (cuenta ? " " + cuenta : "");
    $("#impArchivo").textContent = a.archivo ? a.archivo.replace(/\\/g, "/").split("/").slice(-2).join("/") : "";
    $("#impProg").hidden = false; $("#impProg").style.setProperty("--p", a.total ? Math.min(1, a.hechos / a.total) : 0.3);
  };
  // La pantalla no se apaga mientras se prepara un juego: Android frena las apps con la pantalla apagada.
  async function conLuz(fn) {
    let luz = null;
    const poner = async () => { try { if (!document.hidden) luz = await navigator.wakeLock.request("screen"); } catch {} };
    document.addEventListener("visibilitychange", poner); poner();
    try { return await fn(); }
    finally { document.removeEventListener("visibilitychange", poner); try { luz?.release(); } catch {} $("#impArchivo").textContent = ""; }
  }
  let importando = "", cuentaImp = null;
  escuchar("importar-avance", a => {
    if (!importando) return; // un juego de PlayStation: lo pinta rex-play.js
    if (a.fase === "listo") return;
    if (a.fase === "revisando") return pintarAvance("Ya casi: revisando el juego…", a);
    if (cuentaImp?.fase !== a.fase) { cuentaImp = contador(true); cuentaImp.fase = a.fase; }
    pintarAvance(a.fase === "copiando" ? "Copiando el archivo…" : importando, a, cuentaImp(a));
  });
  $("#btnImportar").onclick = async () => {
    let rutas;
    try { rutas = await inv("plugin:dialog|open", { options: { multiple: true, directory: false, filters: [] } }); }  // .zip, .7z o .exe (Android no filtra bien por .exe; REX revisa el archivo)
    catch (e) { return aviso(String(e), true); }
    rutas = [].concat(rutas || []).map(r => typeof r === "string" ? r : r.path);
    if (!rutas.length) return;
    partes = rutas.length > 1 ? rutas : null; // un .rar partido: se marcan todas sus partes a la vez
    importar(rutas[0]);
  };
  let partes = null;
  async function importar(ruta, unity = false, clave) {
    const m = $("#impMsg"); m.className = "msg"; m.textContent = "Abriendo el archivo…";
    importando = unity ? "Preparando el juego…" : "Descomprimiendo…"; cuentaImp = null;
    $("#btnImportar").disabled = true;
    m.scrollIntoView({ block: "center" });
    try {
      const j = await conLuz(() => inv("juego_importar", { ruta, unity, clave, partes: partes?.includes(ruta) ? partes : null }));
      m.className = "msg ok"; m.textContent = `✓ «${j.nombre}» listo (${mb(j.bytes)})`;
      cargar();
      await devolver(j.id);
      if (unity) prepararUnity(j);
    } catch (e) {
      if (String(e).indexOf("ES_UNITY:") === 0) {
        let datos = {}; try { datos = JSON.parse(String(e).slice(9)); } catch { }
        m.textContent = ""; return ofrecerUnity(ruta, { ...datos, clave });
      }
      if (String(e) === "ES_PLAY" && R.abrirPlay) { m.textContent = ""; return R.abrirPlay(ruta, clave); }
      if (String(e) === "clave:pide" || String(e) === "clave:mala") {
        m.textContent = "";
        const otra = await pedirClave(String(e) === "clave:mala");
        return otra === null ? undefined : await importar(ruta, unity, otra);
      }
      m.className = "msg mal"; m.textContent = String(e);
    }
    finally { importando = ""; $("#btnImportar").disabled = false; $("#impProg").hidden = true; }
  }

  /* ---------------- Unity de Windows: GameNative (Wine + Box64, app aparte) o Moonlight ---------------- */
  function nombreGpu() {
    try {
      const gl = document.createElement("canvas").getContext("webgl"), x = gl.getExtension("WEBGL_debug_renderer_info");
      const n = String(gl.getParameter(x ? x.UNMASKED_RENDERER_WEBGL : gl.RENDERER)); gl.getExtension("WEBGL_lose_context")?.loseContext();
      return n;
    } catch { return ""; }
  }
  const veredicto = async (bytes, dx12) => {
    const v = await inv("unity_veredicto", { renderer: nombreGpu(), bytes: bytes || 0, dx12: !!dx12 });
    if (localStorage.getItem("rex.unity.gn_archivos")) v.gamenative_archivos = true;
    return v;
  };
  const desdePC = () => { if (!R.hayPC()) return R.mostrarConectar(); R.ir("jugar"); $("#btnVer").click(); };
  const propio = t => `<b data-no-traducir>${esc(t)}</b>`; // nombres y rutas: no se traducen
  const ultimaHoja = () => Array.from(document.querySelectorAll("dialog.hoja")).pop();
  // Los botones con data-u no cierran la hoja: así puede esperar a que el jugador vuelva a REX.
  function sinCerrar(d, acciones) {
    d.querySelectorAll("[data-u]").forEach(b => b.onclick = () => acciones[b.dataset.u]());
  }
  // Un solo oyente de «volvió a REX», y se quita al cerrar la hoja.
  let oyeVuelta = null;
  function alVolver(d, fn) {
    if (oyeVuelta) document.removeEventListener("visibilitychange", oyeVuelta);
    const f = () => { if (!document.hidden && d.open) fn(); };
    oyeVuelta = f;
    document.addEventListener("visibilitychange", f);
    d.addEventListener("close", () => document.removeEventListener("visibilitychange", f));
  }
  const pedirPermiso = gamenative => inv("unity_permiso", { gamenative }).catch(e => aviso(String(e), true));

  const FALTA = {
    ram: "Tu celular no da para este juego: le falta memoria RAM. Desde el PC sí lo puedes jugar aquí.",
    grafica: "Tu celular no da para este juego: le falta gráfica. Desde el PC sí lo puedes jugar aquí.",
    "64bits": "Tu celular no da para este juego: le falta un equipo de 64 bits. Desde el PC sí lo puedes jugar aquí.",
  };
  async function ofrecerUnity(ruta, datos) {
    const v = await veredicto(datos.bytes, datos.dx12).catch(() => ({ nivel: 1, falta: "", grafica: "", ram: 0, archivos: false, cabe: true }));
    const dice = v.nivel === 0 ? "🔴 " + (FALTA[v.falta] || FALTA.ram)
      : v.nivel === 2 ? "🟢 Tu celular debería poder con él." : "🟡 Va justo: puede abrir, pero lento o con fallos.";
    const equipo = [v.grafica, v.ram ? v.ram + " GB RAM" : ""].filter(Boolean).join(" · ");
    const aqui = `<button class="b ${v.nivel === 2 ? "primario " : ""}ancho" data-a="aqui"${v.cabe ? "" : " disabled"}>${v.nivel === 0 ? "📱 Intentarlo igual" : "📱 Prepararlo en este celular"}</button>`;
    const pc = `<button class="b ${v.nivel === 2 ? "" : "primario "}ancho" data-a="pc">📺 Jugarlo desde el PC con Moonlight</button>`;
    hoja(`<h2>Es un juego Unity de Windows</h2>
      <p class="ayuda">${propio("«" + (datos.nombre || "") + "»")} <span data-no-traducir>· ${mb(datos.bytes || 0)}</span></p>
      <p class="ayuda">${dice}</p>
      ${equipo ? `<p class="ayuda" data-no-traducir><small>${esc(equipo)}</small></p>` : ""}
      ${v.cabe ? "" : '<p class="ayuda">No hay espacio para prepararlo aquí</p>'}
      <p class="ayuda">Si el juego tiene versión para Android (.apk) o para navegador, esa es la más estable: agrégala y no necesitas nada más.</p>
      ${v.nivel === 2 ? aqui + pc : pc + aqui}`, a => {
      if (a === "aqui") return v.archivos ? importar(ruta, true, datos.clave) : permisoAntes(ruta, datos);
      if (a === "pc") desdePC();
    });
  }
  function permisoAntes(ruta, datos) {
    let pedido = false;
    hoja(`<h2>Un permiso para que se abra solo</h2>
      <p class="ayuda">Con acceso a los archivos, REX deja el juego dentro de GameNative y se abre con un toque. Sin él, lo agregas tú a mano la primera vez.</p>
      <button class="b primario ancho" data-u="dar">Dar el permiso</button>
      <button class="b ancho" data-a="sin">Seguir sin permiso</button>`, a => { if (a === "sin") importar(ruta, true, datos.clave); });
    const d = ultimaHoja();
    sinCerrar(d, { dar: () => { pedido = true; pedirPermiso(false); } });
    alVolver(d, async () => {
      if (!pedido) return;
      pedido = false;
      await veredicto(datos.bytes, datos.dx12).catch(() => null);
      if (!d.open) return;
      d.close(); importar(ruta, true, datos.clave);
    });
  }

  async function abrirGameNative() {
    try {
      if (await inv("abrir_app", { paquete: "app.gamenative" })) return;
      aviso("Baja el .apk de GameNative e instálalo");
      await inv("plugin:opener|open_url", { url: APK_GN });
    } catch (e) { aviso("No pude abrir GameNative: " + e, true); }
  }
  // Después se actualiza solo.
  const APK_GN = "https://github.com/utkarshdalal/GameNative/releases/download/v1.4.2/gamenative-v1.4.2.apk";

  // Los pasos que faltan, con un solo botón para el siguiente. Al volver a REX se mira otra vez.
  async function prepararUnity(j) {
    const mirar = () => veredicto(j.bytes, j.unity?.dx12).catch(e => { aviso(String(e), true); return null; });
    let v = await mirar();
    if (!v) return;
    hoja(`<h2>🎮 ${propio(j.nombre)}</h2><div class="cuerpo" id="uPrep"></div>`, () => {});
    const d = ultimaHoja();
    const pintar = () => {
      const pasos = [];
      if (!v.gamenative) pasos.push("Instalar GameNative (app aparte, gratis y libre)");
      if (!v.gamenative_archivos) pasos.push("Darle a GameNative acceso a los archivos");
      const boton = !v.gamenative ? ["bajar", "⬇ Bajar GameNative"] : !v.gamenative_archivos ? ["permiso", "Dar permiso a GameNative"] : ["jugar", "▶ Jugar"];
      d.querySelector("#uPrep").innerHTML = `
        ${pasos.length ? "<p class=\"ayuda\">Falta:</p>" + pasos.map(p => `<p class="ayuda">• <span>${p}</span></p>`).join("") : '<p class="ayuda">Todo listo.</p>'}
        <p class="ayuda">La primera vez tarda: GameNative baja sus piezas y copia el juego a su memoria.</p>
        ${j.unity?.varios ? `<p class="ayuda"><span>Este juego trae varios .exe: si GameNative pregunta, elige</span> ${propio((j.nombre_original || j.nombre) + ".exe")}</p>` : ""}
        <button class="b primario ancho" data-u="${boton[0]}">${boton[1]}</button>
        ${v.gamenative && !v.gamenative_archivos ? '<button class="b ancho" data-u="igual">Ya lo tiene: abrir</button>' : ""}`;
      sinCerrar(d, {
        bajar: () => inv("plugin:opener|open_url", { url: APK_GN }).catch(e => aviso(String(e), true)),
        permiso: () => pedirPermiso(true),
        jugar: () => { d.close(); jugarUnity(j); },
        // Algún Android puede no decirle a REX qué permisos tiene otra app: que no se quede sin salida.
        igual: () => { localStorage.setItem("rex.unity.gn_archivos", "1"); d.close(); jugarUnity(j); },
      });
    };
    pintar();
    alVolver(d, async () => { const n = await mirar(); if (n && d.open) { v = n; pintar(); } });
  }

  async function jugarUnity(j) {
    if (!j) return;
    const v = await veredicto(j.bytes, j.unity?.dx12).catch(() => null);
    if (v && (!v.gamenative || !v.gamenative_archivos)) return prepararUnity(j);
    if (v && v.nivel === 0 && !localStorage.getItem("rex.unity.aviso." + j.id)) {
      localStorage.setItem("rex.unity.aviso." + j.id, "1");
      return hoja(`<h2>${propio(j.nombre)}</h2>
        <p class="ayuda">🔴 ${FALTA[v.falta] || FALTA.ram}</p>
        <button class="b primario ancho" data-a="pc">📺 Jugarlo desde el PC</button>
        <button class="b ancho" data-a="igual">Abrir igual</button>`, a => {
        if (a === "igual") abrirUnity(j, v);
        if (a === "pc") desdePC();
      });
    }
    abrirUnity(j, v);
  }
  const modoUnity = (id, v) => localStorage.getItem("rex.unity.modo." + id) || (v?.nivel === 1 ? "ligero" : "normal");
  async function abrirUnity(j, v) {
    let r;
    try { r = await inv("unity_abrir", { id: j.id, modo: modoUnity(j.id, v), agregado: !!localStorage.getItem("rex.unity.agregado." + j.id) }); }
    catch (e) { return hoja(`<h2>No pude abrir el juego</h2><p class="ayuda">${esc(String(e))}</p>`, () => {}); }
    if (r === "falta") return prepararUnity(j);
    if (r === "a_mano") return agregarAMano(j, v);
    cargar(); // puede haber pasado a la carpeta de GameNative
  }
  function agregarAMano(j, v) {
    let pedido = false;
    const carpeta = String(j.carpeta || "").replace("/storage/emulated/0/Download", "Descargas").split("/").join(" › ");
    hoja(`<h2>Agrégalo una vez en GameNative</h2>
      <p class="ayuda">1. En GameNative toca Skip login y luego ＋.</p>
      <p class="ayuda">2. Elige la carpeta:<br>${propio(carpeta)}</p>
      <p class="ayuda">3. Vuelve a REX.</p>
      <button class="b primario ancho" data-u="abrir">Abrir GameNative</button>
      <button class="b ancho" data-a="ya">Ya lo agregué</button>
      <button class="b ancho" data-u="dar">Dar el permiso y que se haga solo</button>`, a => {
      if (a !== "ya") return;
      localStorage.setItem("rex.unity.agregado." + j.id, "1"); abrirUnity(j, v);
    });
    const d = ultimaHoja();
    sinCerrar(d, { abrir: abrirGameNative, dar: () => { pedido = true; pedirPermiso(false); } });
    alVolver(d, () => { if (!pedido) return; d.close(); abrirUnity(j, v); });
  }

  // En las opciones del juego: dos interruptores que se guardan y la ayuda.
  const OPCIONES_UNITY = `
    <label class="rxm-sw"><span>🍃 Más ligero (menos resolución)</span> <input type="checkbox" data-um="ligero"></label>
    <label class="rxm-sw"><span>🛡 Más estable (si se cierra o sale negro)</span> <input type="checkbox" data-um="estable"></label>
    <button class="b ancho" data-a="ayudaunity">❔ Ayuda con este juego</button>`;
  function ponerOpcionesUnity(j) {
    const d = ultimaHoja(), cajas = Array.from(d.querySelectorAll("[data-um]"));
    const pintar = v => { const m = modoUnity(j.id, v).split("-"); cajas.forEach(c => c.checked = m.indexOf(c.dataset.um) >= 0); };
    cajas.forEach(c => c.onchange = () => {
      localStorage.setItem("rex.unity.modo." + j.id, cajas.filter(x => x.checked).map(x => x.dataset.um).join("-") || "normal");
    });
    pintar();
    veredicto(j.bytes, j.unity?.dx12).then(pintar, () => {});
  }
  function ayudaUnity() {
    hoja(`<h2>Ayuda con este juego</h2>
      <p class="ayuda">1. Prueba «Más estable».</p>
      <p class="ayuda">2. En GameNative, abre los ajustes del juego y pon FEXCore o Box64 en «Stability».</p>
      <p class="ayuda">3. Si nada funciona, juégalo desde el PC.</p>
      <p class="ayuda">Las partidas quedan dentro de GameNative: REX no las puede leer ni ponerles trucos.</p>`, () => {});
  }

  /* ---------------- RPG Maker XP / VX / VX Ace (mkxp-z), se baja una sola vez ---------------- */
  const RGSS = m => m === "rpgmaker-xp" || m === "rpgmaker-vx" || m === "rpgmaker-vxace";
  async function conAvance(texto, evento, fn) {
    const b = $("#impProg"), m = $("#impMsg");
    R.ir("telefono"); m.className = "msg"; m.textContent = texto; b.hidden = false; b.style.setProperty("--p", 0.02);
    m.scrollIntoView({ block: "center" });
    const cuenta = contador(evento !== "renpy-avance"); // Ren'Py cuenta archivos, no bytes
    const fuera = await escuchar(evento, x => { if (!x.listo) pintarAvance(texto, x, cuenta(x)); });
    try { const r = await conLuz(fn); m.textContent = ""; return r; }
    catch (e) { m.className = "msg mal"; m.textContent = String(e); throw e; }
    finally { b.hidden = true; fuera?.(); }
  }
  function ofrecerMkxpz(id) {
    hoja(`<h2>Falta una pieza para este juego</h2>
      <p class="ayuda">Los juegos de RPG Maker XP, VX y VX Ace corren con <b>mkxp-z</b> (gratis y libre). Se baja una sola vez, unos 45 MB, desde la página de REX en GitHub. Mejor con Wi-Fi.</p>
      <p class="ayuda">Necesita un teléfono con 3 GB de RAM o más; en teléfonos más justos puede ir lento.</p>
      <button class="b primario ancho" data-a="bajar">⬇ Bajar y jugar</button>`, async a => {
      if (a !== "bajar") return;
      try { aviso("✓ " + await conAvance("Bajando mkxp-z…", "modulo-avance", () => inv("modulo_bajar", { modulo: "mkxpz" }))); jugar(id); } catch {}
    });
  }
  function ofrecerRenpy(id, modulo) {
    const viejo = modulo === "renpy7";
    hoja(`<h2>Falta una pieza para este juego</h2>
      <p class="ayuda">Los juegos Ren'Py corren con <b>Ren'Py Web</b>, el motor oficial para el navegador (gratis y libre)${viejo ? ", en su versión para juegos antiguos (Ren'Py 6 y 7)" : ""}. Se baja una sola vez, unos 20 MB, desde la página de REX en GitHub. Mejor con Wi-Fi.</p>
      <p class="ayuda">Necesita un teléfono con 3 GB de RAM o más. Las imágenes y la música se cargan mientras juegas: la primera vez que aparecen pueden verse borrosas un instante.</p>
      <button class="b primario ancho" data-a="bajar">⬇ Bajar y jugar</button>`, async a => {
      if (a !== "bajar") return;
      try { aviso("✓ " + await conAvance("Bajando Ren'Py Web…", "modulo-avance", () => inv("modulo_bajar", { modulo }))); jugar(id); } catch {}
    });
  }
  function ofrecerKirikiri(id) {
    hoja(`<h2>Falta una pieza para este juego</h2>
      <p class="ayuda">Las novelas visuales Kirikiri corren con <b>Kirikiri SDL2</b> (gratis y libre). Se baja una sola vez, unos 5 MB, desde la página de REX en GitHub.</p>
      <p class="ayuda">Toca para avanzar y con <b>dos dedos</b> abres el menú del juego (el clic derecho del PC). Los videos de Windows (.wmv, .mpg) no se ven en el teléfono.</p>
      <button class="b primario ancho" data-a="bajar">⬇ Bajar y jugar</button>`, async a => {
      if (a !== "bajar") return;
      try { aviso("✓ " + await conAvance("Bajando Kirikiri…", "modulo-avance", () => inv("modulo_bajar", { modulo: "kirikiri" }))); jugar(id); } catch {}
    });
  }
  function ofrecerAlice(id) {
    hoja(`<h2>Falta una pieza para este juego</h2>
      <p class="ayuda">Los juegos de AliceSoft (Evenicle, Rance 01, 02, VI…) corren con <b>xsystem4</b> (gratis y libre). Se baja una sola vez, unos 5 MB, desde la página de REX en GitHub.</p>
      <p class="ayuda">Toca para avanzar, <b>deja el dedo quieto</b> para pasar texto rápido y con <b>dos dedos</b> haces clic derecho. Rance 03, Rance X y los más nuevos todavía no corren.</p>
      <button class="b primario ancho" data-a="bajar">⬇ Bajar y jugar</button>`, async a => {
      if (a !== "bajar") return;
      try { aviso("✓ " + await conAvance("Bajando xsystem4…", "modulo-avance", () => inv("modulo_bajar", { modulo: "alicesoft" }))); jugar(id); } catch {}
    });
  }
  // Aquí va abrirJuego y no jugar: jugar no hace nada mientras se está abriendo, y el juego se quedaba sin abrir.
  async function prepararRenpy(id) {
    try { await conAvance("Preparando el juego (solo la primera vez, puede tardar unos minutos)…", "renpy-avance", () => inv("juego_preparar_renpy", { id })); await abrirJuego(id); } catch {}
  }
  async function prepararXP(id) {
    try { await conAvance("Preparando el juego (solo la primera vez)…", "xp-avance", () => inv("juego_preparar_xp", { id })); await abrirJuego(id); } catch {}
  }
  // El RTP son los gráficos y sonidos comunes de RPG Maker. Muchos juegos ya lo traen; si no, se agrega una vez.
  function agregarRTP() {
    hoja(`<h2>Agregar RTP</h2>
      <p class="ayuda">Algunos juegos de XP/VX/VX Ace usan el <b>RTP</b> (gráficos y sonidos comunes de RPG Maker) que no viene dentro del juego. REX no puede incluirlo: agrégalo tú una vez y sirve para todos tus juegos.</p>
      <p class="ayuda">En tu PC está en <b>C:\\Program Files (x86)\\Common Files\\Enterbrain\\</b> (carpetas RGSS, RGSS2 o RGSS3). Comprime la carpeta <b>Standard</b>, <b>RPGVX</b> o <b>RPGVXAce</b> en un .zip y pásalo al teléfono.</p>
      <button class="b primario ancho" data-a="elegir">📁 Elegir el .zip del RTP</button>`, async a => {
      if (a !== "elegir") return;
      let ruta; try { ruta = await inv("plugin:dialog|open", { options: { multiple: false, directory: false, filters: [] } }); } catch (e) { return aviso(String(e), true); }
      if (!ruta) return;
      try { aviso("✓ RTP «" + await conAvance("Guardando el RTP…", "nada", () => inv("rtp_importar", { ruta: typeof ruta === "string" ? ruta : ruta.path })) + "» listo"); } catch {}
    });
  }

  /* ---------------- EasyRPG (RPG Maker 2000/2003), se baja una sola vez ---------------- */
  function ofrecerEasyRPG(id) {
    hoja(`<h2>Falta una pieza para este juego</h2>
      <p class="ayuda">Los juegos de RPG Maker 2000/2003 corren con <b>EasyRPG Player</b> (gratis y libre). Se baja una sola vez, unos 6 MB, desde la página de REX en GitHub.</p>
      <button class="b primario ancho" data-a="bajar">⬇ Bajar EasyRPG y jugar</button>`, async a => {
      if (a !== "bajar") return;
      try { aviso("✓ " + await conAvance("Bajando EasyRPG…", "modulo-avance", () => inv("modulo_bajar"))); jugar(id); } catch {}
    });
  }

  /* ---------------- ajustes de pantalla del juego (pedido de Qol) ----------------
     Se guardan por juego (rex.vista.<id>) y el último usado queda como base para los nuevos. */
  const VISTA_BASE = { ajuste: "encajar", zoom: 100, pos: "centro", nitido: false, orient: "horizontal", completa: true, encendida: true };
  // Antes de la v0.45 «Pantalla completa» no hacía nada: quien la apagó probando la recupera encendida (una sola vez).
  if (!localStorage.getItem("rex.completa45")) {
    try {
      Object.keys(localStorage).filter(k => k.startsWith("rex.vista")).forEach(k => { const v = JSON.parse(localStorage.getItem(k)); delete v.completa; localStorage.setItem(k, JSON.stringify(v)); });
    } catch {}
    localStorage.setItem("rex.completa45", "1");
  }
  const vistaDe = id => {
    let v = {}; try { v = JSON.parse(localStorage.getItem("rex.vista." + id) || localStorage.getItem("rex.vista") || "{}"); } catch {}
    // v0.41: hacia dónde girar es del jugador, no de cada juego (rex.girar).
    return Object.assign({}, VISTA_BASE, v, localStorage.getItem("rex.girar") ? { orient: localStorage.getItem("rex.girar") } : {});
  };
  const guardarVista = (id, v) => { const t = JSON.stringify(v); localStorage.setItem("rex.vista." + id, t); localStorage.setItem("rex.vista", t); localStorage.setItem("rex.girar", v.orient); };
  // Las barras de Android, para los WebView viejos (capa.rs barras_medir). Al girar cambian de sitio.
  const barras = () => inv("barras_medir").catch(() => {});
  barras(); setTimeout(barras, 800); addEventListener("resize", barras);
  // El WebView de Android no deja screen.orientation.lock: lo gira la app (capa.rs pantalla_girar).
  const girar = modo => inv("pantalla_girar", { modo }).catch(() => (modo === "auto" ? screen.orientation?.unlock?.() :
    screen.orientation?.lock?.(modo === "vertical" ? "portrait" : modo === "izquierda" ? "landscape-primary" : modo === "derecha" ? "landscape-secondary" : "landscape"))?.catch?.(() => {}));
  let candado = null;
  async function mantenerEncendida() { try { if (!candado && !document.hidden) { candado = await navigator.wakeLock.request("screen"); candado.onrelease = () => (candado = null); } } catch {} }
  function soltarEncendida() { try { candado?.release(); } catch {} candado = null; }
  const completa = si => inv("pantalla_completa", { si }).catch(() => {}).then(() => [300, 1500].forEach(t => setTimeout(barras, t)));  // la barra vuelve después de girar
  completa(false);   // por si la página se recargó con un juego abierto
  async function ponerPantalla(v) {
    completa(v.completa);
    try {
      if (v.completa && !document.fullscreenElement) await document.documentElement.requestFullscreen?.({ navigationUI: "hide" });
      if (!v.completa && document.fullscreenElement) await document.exitFullscreen();
    } catch {}
    try { await girar(v.orient); } catch {}
  }
  function aplicarVista(v) {
    const m = $("#juegoMarco");
    // Tamaño y posición: se escala el marco entero (vale para todos los motores y los toques siguen bien).
    m.style.transformOrigin = v.pos === "arriba" ? "50% 0" : "50% 50%";
    m.style.transform = v.zoom === 100 ? "" : `scale(${v.zoom / 100})`;
    $("#visor").classList.toggle("arriba", v.pos === "arriba");
    // Estirar y píxeles nítidos los hace shim.js dentro del juego.
    alJuego({ op: "vista", ajuste: v.ajuste, nitido: v.nitido });
    ponerPantalla(v);
    v.encendida ? mantenerEncendida() : soltarEncendida();
  }
  addEventListener("focus", () => { if (enJuego && vistaDe(enJuego).completa) completa(true); });   // el teclado o un aviso las devuelve
  document.addEventListener("visibilitychange", () => { if (enJuego && !document.hidden && vistaDe(enJuego).encendida) mantenerEncendida(); });
  function hojaPantalla() {
    const id = enJuego; if (!id) return;
    const v = vistaDe(id);
    const op = (clave, valor, texto) => `<button class="b${v[clave] === valor ? " primario" : ""}" data-a="${clave}:${valor}">${texto}</button>`;
    const sinLuz = !("wakeLock" in navigator);
    const si = (a, on, texto) => `<button class="b rv" role="switch" aria-checked="${!!on}" data-a="${a}"><span>${texto}</span><i></i></button>`;
    hoja(`<h2>Pantalla del juego</h2>
      <p class="ayuda">Se guarda para este juego.</p>
      <h3>Forma</h3><div class="fila">${op("ajuste", "encajar", "Con bordes negros")}${op("ajuste", "estirar", "Llenar toda la pantalla")}</div>
      <h3>Tamaño: ${v.zoom} %</h3><div class="fila"><button class="b" data-a="zoom:-10">Más pequeño</button><button class="b" data-a="zoom:0">100 %</button><button class="b" data-a="zoom:10">Más grande</button></div>
      <h3>Posición</h3><div class="fila">${op("pos", "centro", "Centro")}${op("pos", "arriba", "Arriba (botones abajo)")}</div>
      <h3>Girar (para todos los juegos)</h3><div class="fila">${op("orient", "horizontal", "Horizontal")}${op("orient", "izquierda", "Fija a la izquierda")}${op("orient", "derecha", "Fija a la derecha")}${op("orient", "vertical", "Vertical")}${op("orient", "auto", "Como esté el teléfono")}</div>
      ${si("completa:" + !v.completa, v.completa, "Pantalla completa")}
      ${si("nitido:" + !v.nitido, v.nitido, "Píxeles nítidos")}
      ${sinLuz ? "" : si("encendida:" + !v.encendida, v.encendida, "No apagar la pantalla")}
      ${si("fps", verFps(), "Ver FPS y temperatura")}
      <div class="fila"><button class="b" data-a="teclado">Sacar teclado</button><button class="b" data-a="restablecer">Como al principio</button></div>
      <p class="ayuda">«Llenar» y «Píxeles nítidos» solo en RPG Maker MV/MZ y 2000/2003.</p>`, a => {
      if (a === "teclado") return alJuego({ op: "mando", accion: "teclado", valor: true });
      if (a === "fps") { ponerFps(!verFps()); return hojaPantalla(); }
      if (a === "restablecer") Object.assign(v, VISTA_BASE);
      else {
        const [k, x] = a.split(":");
        if (k === "zoom") v.zoom = x === "0" ? 100 : Math.max(50, Math.min(200, v.zoom + Number(x)));
        else v[k] = x === "true" ? true : x === "false" ? false : x;
      }
      guardarVista(id, v); aplicarVista(v); hojaPantalla();
    });
  }

  /* ---------------- visor ---------------- */
  let enJuego = null, origenJuego = "";
  let abriendo = false;
  async function jugar(id) {
    if (abriendo || enJuego) return; // tocar ▶ dos veces mientras se miran las partidas del PC
    abriendo = true;
    try { await window.REX_ENLACE?.antes(id); await abrirJuego(id); } finally { abriendo = false; }
  }
  async function abrirJuego(id) {
    let url;
    try { url = await inv("juego_abrir", { id }); }
    catch (e) {
      const m = String(e);
      if (m === "FALTA_EASYRPG") return ofrecerEasyRPG(id);
      if (m === "FALTA_MKXPZ") return ofrecerMkxpz(id);
      if (m === "PREPARAR_XP") return prepararXP(id);
      if (m.startsWith("FALTA_RENPY:")) return ofrecerRenpy(id, m.slice(12));
      if (m === "PREPARAR_RENPY") return prepararRenpy(id);
      if (m === "FALTA_KIRIKIRI") return ofrecerKirikiri(id);
      if (m === "FALTA_ALICESOFT") return ofrecerAlice(id);
      if (m === "ABRIR_UNITY") return jugarUnity(LOCALES.find(x => x.id === id));
      return aviso(m, true);
    }
    // XP/VX/VX Ace necesita la página "aislada" (memoria compartida): se abre a pantalla completa,
    // fuera del visor. El botón atrás de Android o ✕ vuelve a REX.
    if (LOCALES.find(x => x.id === id && RGSS(x.motor))) {
      await ponerPantalla(vistaDe(id));
      localStorage.setItem("rex.jugado", id); // al volver, REX se carga de nuevo: ahí se pasan las partidas
      localStorage.setItem("rex.logros.sale", JSON.stringify({ id, t: Date.now(), n: LOCALES.find(x => x.id === id)?.nombre }));
      location.href = url + "?modo=" + modoDe(id) + conFps() + mandoUrl() + "&volver=" + encodeURIComponent(location.href.split("#")[0]);
      return;
    }
    localStorage.setItem("rex.abierto", id);
    enJuego = id; origenJuego = new URL(url).origin; diag = { errores: [], faltan: [], fallo: null, desde: Date.now() };
    // El fondo animado y la app se detienen mientras juegas (menos batería y RAM).
    document.body.classList.add("jugando");
    $("#visor").hidden = false; $("#app").hidden = true;
    $("#juegoMarco").src = url + "?modo=" + modoDe(id) + conFps();
    $("#juegoMarco").focus();
    history.pushState({ juego: id }, "");
    aplicarVista(vistaDe(id));
    mostrarBotones();
    if (Number(localStorage.getItem("rex.comosalir") || 0) < 3) {
      localStorage.setItem("rex.comosalir", Number(localStorage.getItem("rex.comosalir") || 0) + 1);
      aviso("Para salir: toca ⋯ arriba a la izquierda, o atrás dos veces");
    }
  }
  // En XP/VX no hay mensajes con el juego: el tamaño de los botones y la vibración elegidos en Ajustes van en la dirección.
  const mandoUrl = () => { try { const c = JSON.parse(localStorage.getItem("rex.mando") || "{}"); return c.sello ? "&mando=" + encodeURIComponent(JSON.stringify({ escala: c.escala || 1, vibrar: c.vibrar !== false, sello: c.sello })) : ""; } catch { return ""; } };
  let tragarAtras = false, saliendo = false, alSacar = null;
  async function salir() {
    if (!enJuego || saliendo) return;
    saliendo = true;
    // Se le pide al juego que entregue lo último que guardó (2 s como mucho si no contesta).
    await new Promise(r => { alSacar = r; alJuego({ op: "sacar" }); setTimeout(r, 2000); });
    alSacar = null; saliendo = false;
    const jugado = enJuego;
    // Se cambia el marco por uno nuevo: libera la memoria del juego al momento y borra el historial
    // que el juego dejó dentro del marco (con él, «atrás» se quedaba dando vueltas dentro del juego).
    const viejo = $("#juegoMarco"), nuevo = viejo.cloneNode(false);
    nuevo.removeAttribute("src"); viejo.replaceWith(nuevo);
    $("#visor").hidden = true; $("#app").hidden = false;
    document.body.classList.remove("jugando");
    enJuego = null; $("#visorBotones").hidden = panelAbierto = false; localStorage.removeItem("rex.abierto");
    soltarEncendida();
    completa(false);
    try { girar("auto"); screen.orientation?.unlock?.(); if (document.fullscreenElement) await document.exitFullscreen(); } catch {}
    inv("juego_cerrar").catch(() => {}).then(() => window.REX_ENLACE?.despues(jugado));
    // Quita la entrada que puso jugar() sin que el «atrás» se lea como «atrás dentro del juego».
    if (history.state?.juego) { tragarAtras = true; history.back(); setTimeout(() => (tragarAtras = false), 800); }
    cargar();
  }
  const alJuego = m => $("#juegoMarco").contentWindow?.postMessage(Object.assign({ rex: true }, m), origenJuego);
  let tBot;
  // El ⋯ se ilumina un momento al entrar y la lista se cierra sola si no la tocas.
  function mostrarBotones(abrir) {
    const b = $("#visorBotones"); b.classList.add("ver"); b.classList.toggle("abierto", !!abrir);
    b.querySelector(".asa").setAttribute("aria-expanded", !!abrir);
    clearTimeout(tBot); tBot = setTimeout(() => { b.classList.remove("ver", "abierto"); b.querySelector(".asa").setAttribute("aria-expanded", false); }, abrir ? 10000 : 2500);
  }
  $("#visorBotones").addEventListener("click", async e => {
    const v = e.target.closest("[data-v]")?.dataset.v;
    if (!v) { if (e.target === e.currentTarget) mostrarBotones(false); return; }   // el velo: tocar fuera cierra
    if (v === "abrir") return mostrarBotones(!$("#visorBotones").classList.contains("abierto"));
    mostrarBotones(false);
    if (v === "menu") alJuego({ op: "menu" });
    if (v === "atras") alJuego({ op: "atras" });
    if (v === "mando") alJuego({ op: "mando", accion: "menu" });
    if (v === "teclado") alJuego({ op: "mando", accion: "teclado" });
    if (v === "pantalla") hojaPantalla();
    if (v === "informe") hojaInforme();
    // Antes: confirm() nativo (en el APK a veces no sale y devuelve «no») + history.back() (se leía como
    // «atrás» del juego y pedía pulsar otra vez). Ahora pregunta con una hoja de REX y sale directo.
    if (v === "salir") preguntarSalir();
  });
  const preguntarSalir = () => hoja(`<h2>¿Salir del juego?</h2><p class="ayuda">Guarda antes en el juego si no lo has hecho.</p>
      <button class="b primario ancho" data-a="salir">Salir</button>`, a => a === "salir" && salir());
  window.REX_PREGUNTAR_SALIR = () => enJuego && preguntarSalir();
  /* ---------------- «el juego no carga»: motivo, qué hacer y copiar informe ----------------
     (pedido de Qol: que REX diga por qué y deje mandar el informe). Lo llena shim.js con op error/falta/fallo. */
  let diag = { errores: [], faltan: [], fallo: null, desde: 0 };
  function motivo() {
    const f = diag.fallo, t = [f?.nombre, f?.texto, f?.pila, ...diag.errores.map(e => e.texto)].join(" ");
    const plugin = (t.match(/js\/plugins\/([^/:?\s)]+)\.js/) || [])[1];
    if (/Failed to load|LoadError/i.test(t) && /data\//.test(t)) return ["Falta un archivo de datos del juego (" + esc((t.match(/data\/[^\s"']+/) || [""])[0]) + ").", "El .zip está incompleto. Vuelve a comprimir la carpeta COMPLETA del juego (la que tiene www o data) y agrégalo otra vez."];
    if (/WebView viejo/.test(t)) return ["Este juego necesita un «Android System WebView» más nuevo.", "Actualízalo gratis en Google Play (y también Chrome), cierra REX y vuelve a abrir el juego."];
    if (/out of memory|allocation failed|Array buffer allocation|memory access out of bounds/i.test(t)) return ["Al celular se le acabó la memoria.", "Cierra las otras apps y vuelve a abrirlo. En ⋯ › Pantalla baja el tamaño. Los juegos muy grandes pueden no caber."];
    if (/WebGL|Could not set video mode|Failed to initialize graphics|context lost|CONTEXT_LOST/i.test(t)) return ["El celular no pudo arrancar los gráficos del juego.", "Actualiza «Android System WebView» en Google Play, cierra otras apps y vuelve a abrirlo."];
    if (/process|Cannot find module|require|nw\.|NW\.js/.test(t)) return ["Un plugin del juego está hecho solo para PC" + (plugin ? " (" + esc(plugin) + ")" : "") + ".", "Copia el informe y mándalo para que REX lo cubra."];
    if (plugin) return ["Falló el plugin «" + esc(plugin) + "» del juego.", "Copia el informe y mándalo. A veces se arregla apagando ese plugin en js/plugins.js de la carpeta del juego."];
    if (f) return ["El juego encontró un error y se detuvo.", "Copia el informe y mándalo para revisarlo."];
    if (diag.faltan.length) return ["Faltan " + diag.faltan.length + " archivos, pero el juego sigue.", "Si ves imágenes vacías o silencio, el .zip está incompleto: comprime la carpeta COMPLETA del juego."];
    if (diag.errores.length) return ["El juego avisó " + diag.errores.length + " errores, pero sigue.", "Si algo no funciona, copia el informe y mándalo."];
    return ["No hay errores registrados en este juego.", "Si se queda en negro, espera unos segundos más y vuelve a mirar aquí."];
  }
  async function informe() {
    const j = LOCALES.find(x => x.id === enJuego) || {};
    let ver = "?", servidor = [];
    try { ver = await inv("plugin:app|version"); } catch {}
    try { servidor = await (await fetch(origenJuego + "/" + enJuego + "/__rex/faltan.json")).json(); } catch {}
    const faltan = [...new Set([...diag.faltan.map(f => f.que + ": " + f.url.replace(origenJuego, "")), ...servidor.map(f => "pedido: " + f)])];
    const [m, q] = motivo();
    return [
      "INFORME DE REX (celular)", "REX " + ver + " · " + new Date().toISOString(),
      "Juego: " + (j.nombre || enJuego) + " · " + (j.motor || "?") + " · " + Math.round((j.bytes || 0) / 1048576) + " MB",
      "Celular: " + navigator.userAgent, "Pantalla: " + screen.width + "x" + screen.height + " · RAM: " + (navigator.deviceMemory || "?") + " GB",
      "Abierto hace: " + Math.round((Date.now() - diag.desde) / 1000) + " s",
      "Motivo: " + m.replace(/<[^>]+>/g, ""), "Qué hacer: " + q,
      diag.fallo ? "\nERROR QUE PARÓ EL JUEGO:\n" + diag.fallo.nombre + ": " + diag.fallo.texto + "\n" + diag.fallo.pila : "",
      diag.errores.length ? "\nERRORES (" + diag.errores.length + "):\n" + diag.errores.map(e => "- " + e.texto + (e.donde ? " @ " + e.donde : "") + (e.pila ? "\n  " + e.pila.split("\n").slice(0, 4).join("\n  ") : "")).join("\n") : "",
      faltan.length ? "\nARCHIVOS QUE FALTAN (" + faltan.length + "):\n" + faltan.map(f => "- " + f).join("\n") : "",
    ].filter(Boolean).join("\n");
  }
  async function copiar(t) {
    try { await navigator.clipboard.writeText(t); return true; } catch {}
    const a = document.createElement("textarea"); a.value = t; document.body.appendChild(a); a.select();
    let ok = false; try { ok = document.execCommand("copy"); } catch {} a.remove(); return ok;
  }
  function hojaInforme() {
    if (!enJuego) return;
    const [m, q] = motivo();
    hoja(`<h2>${diag.fallo ? "El juego no pudo seguir" : "Informe del juego"}</h2>
      <p><b>${m}</b></p><p class="ayuda">${esc(q)}</p>
      ${diag.fallo ? `<p class="ayuda"><code>${esc((diag.fallo.nombre + ": " + diag.fallo.texto).slice(0, 200))}</code></p>` : ""}
      <button class="b primario ancho" data-a="copiar">Copiar informe</button>
      ${diag.fallo ? '<button class="b ancho" data-a="salir">Salir del juego</button>' : ""}`, async a => {
      if (a === "salir") return salir();
      if (a === "copiar") aviso(await copiar(await informe()) ? "Informe copiado: pégalo en el chat" : "No pude copiar el informe", false);
    });
  }
  // Botón atrás de Android: primero intenta "cancelar" en el juego; si se pulsa dos veces seguidas, sale.
  let ultimoAtras = 0, panelAbierto = false;
  addEventListener("popstate", () => {
    if (tragarAtras) { tragarAtras = false; return; }
    if (!enJuego) return;
    if (!atrasEnJuego()) history.pushState({ juego: enJuego }, "");
  });
  // true = sale del juego.
  function atrasEnJuego() {
    // Con el menú de controles, la edición o el teclado abiertos, «atrás» los cierra y no cuenta para salir.
    if (panelAbierto) { ultimoAtras = 0; alJuego({ op: "atras" }); return false; }
    if (Date.now() - ultimoAtras < 1500) { salir(); return true; }
    ultimoAtras = Date.now();
    alJuego({ op: "atras" });
    aviso("Pulsa atrás otra vez para salir del juego");
    return false;
  }
  // En el APK atrás llega por REX_ATRAS (app.js), sin gastar el historial.
  window.REX_JUEGO_ATRAS = () => { if (!enJuego) return false; atrasEnJuego(); return true; };
  document.addEventListener("visibilitychange", () => enJuego && alJuego({ op: document.hidden ? "pausa" : "seguir" }));

  // Mensajes del juego (solo del origen del juego abierto).
  addEventListener("message", async e => {
    const d = e.data;
    if (!enJuego || e.origin !== origenJuego || !d || d.rex !== true) return;
    if (d.op === "guardar") {
      try { await inv("juego_guardar", { id: enJuego, archivo: d.archivo, datos: d.datos }); if (d.datos && !d.callado) aviso("Partida guardada"); }
      catch (err) { aviso("No pude guardar: " + err, true); }
    }
    if (d.op === "partida") aviso("Partida guardada");
    if (d.op === "sacadas") alSacar?.();
    if (d.op === "salir") d.preguntar ? preguntarSalir() : salir();
    if (d.op === "panel") $("#visorBotones").hidden = panelAbierto = !!d.abierto;
    if (d.op === "aviso") aviso(d.texto);
    if (d.op === "error") { console.warn("[juego]", d.texto); if (diag.errores.length < 30) diag.errores.push(d); }
    if (d.op === "falta" && diag.faltan.length < 60 && !diag.faltan.some(f => f.url === d.url)) diag.faltan.push(d);
    if (d.op === "fallo" && !diag.fallo) { diag.fallo = d; hojaInforme(); }
    // Los botones táctiles: se guardan aquí para que todos los juegos usen las mismas configuraciones.
    if (d.op === "mando" && d.cfg) try { localStorage.setItem("rex.mando", JSON.stringify(d.cfg)); } catch {}
  });
  // En captura: el marco se cambia por uno nuevo al salir, así el aviso sigue valiendo.
  document.addEventListener("load", e => {
    if (e.target?.id !== "juegoMarco") return;
    panelAbierto = false;
    const c = localStorage.getItem("rex.mando");
    if (enJuego && c) setTimeout(() => alJuego({ op: "mando", accion: "importar", valor: c }), 300);
    if (enJuego) setTimeout(() => enJuego && alJuego({ op: "vista", ...vistaDe(enJuego) }), 300);
  }, true);

  /* ---------------- traducir en el teléfono ---------------- */
  // Mismos proveedores que REX del PC (menos el traductor sin internet, que gasta mucha RAM aquí).
  const PROV = {
    gemini: { n: "Gemini (gratis con límites)", tipo: "openai", url: "https://generativelanguage.googleapis.com/v1beta/openai", modelo: "gemini-3.5-flash-lite", lote: 40, clave: true, ayuda: "Gratis con límites por minuto y por día. Clave en aistudio.google.com." },
    groq: { n: "Groq (muy rápido)", tipo: "openai", url: "https://api.groq.com/openai/v1", modelo: "openai/gpt-oss-20b", lote: 20, clave: true, ayuda: "Muy rápido, con límite por minuto. Clave en console.groq.com." },
    openrouter: { n: "OpenRouter", tipo: "openrouter", url: "https://openrouter.ai/api/v1", modelo: "openrouter/free", lote: 20, clave: true, ayuda: "«openrouter/free» elige un modelo gratis. Clave en openrouter.ai." },
    mistral: { n: "Mistral", tipo: "mistral", url: "https://api.mistral.ai/v1", modelo: "mistral-small-latest", lote: 30, clave: true, ayuda: "Plan gratis de prueba. Clave en console.mistral.ai." },
    cerebras: { n: "Cerebras", tipo: "cerebras", url: "https://api.cerebras.ai/v1", modelo: "gpt-oss-120b", lote: 30, clave: true, ayuda: "Rapidísimo, plan gratis por día. Clave en cloud.cerebras.ai." },
    deepl: { n: "DeepL", tipo: "deepl", url: "", modelo: "", lote: 50, clave: true, ayuda: "Sin IA generativa. 500 000 caracteres gratis al mes." },
    azure: { n: "Azure Translator", tipo: "azure", url: "https://api.cognitive.microsofttranslator.com", modelo: "", lote: 50, clave: true, ayuda: "Sin IA generativa. 2 millones de caracteres gratis al mes." },
    pc: { n: "Ollama de mi PC (gratis)", tipo: "ollama", url: "", modelo: "qwen3.5:4b", lote: 12, clave: false, ayuda: "Usa la IA de tu PC por el Wi-Fi de casa (REX del PC encendido y emparejado)." },
  };
  const CLAVES = {}; // solo en memoria, nunca en disco
  const PREF = Object.assign({ prov: "gemini", origen: "en", destino: "es", modelos: {} }, JSON.parse(localStorage.getItem("rex.tlocal") || "{}"));
  const guardarPref = () => localStorage.setItem("rex.tlocal", JSON.stringify(PREF));
  $("#tlProv").innerHTML = Object.entries(PROV).map(([k, p]) => `<option value="${k}">${esc(p.n)}</option>`).join("");
  let tlJ = null, corriendo = false, pausa = false;

  function elegirProv(k) {
    PREF.prov = k; guardarPref();
    const p = PROV[k]; $("#tlProv").value = k; $("#tlAyuda").textContent = p.ayuda;
    $("#tlCampoModelo").hidden = !p.modelo; $("#tlModelo").value = PREF.modelos[k] || p.modelo;
    $("#tlCampoClave").hidden = !p.clave; $("#tlClave").value = CLAVES[k] || "";
    $("#tlCampoRegion").hidden = k !== "azure";
    llenarRespaldo();
  }
  $("#tlProv").onchange = e => elegirProv(e.target.value);
  $("#tlClave").oninput = e => (CLAVES[PREF.prov] = e.target.value.trim());
  $("#tlModelo").onchange = e => { PREF.modelos[PREF.prov] = e.target.value.trim(); guardarPref(); };
  ["tlOrigen", "tlDestino"].forEach(i => ($("#" + i).onchange = e => { PREF[i === "tlOrigen" ? "origen" : "destino"] = e.target.value; guardarPref(); analizar(); }));

  // Igual que en el PC: si el traductor principal falla, se sigue con el de respaldo.
  function llenarRespaldo() {
    const s = $("#tlRespaldo");
    s.innerHTML = '<option value="">Nadie (detenerse)</option>' + Object.entries(PROV).filter(([k]) => k !== PREF.prov).map(([k, p]) => `<option value="${k}">${esc(p.n)}</option>`).join("");
    s.value = PREF.respaldo && PREF.respaldo !== PREF.prov ? PREF.respaldo : "";
  }
  $("#tlRespaldo").onchange = e => { PREF.respaldo = e.target.value; guardarPref(); };
  function respaldo() {
    const r = $("#tlRespaldo").value;
    if (!r) return null;
    if (PROV[r].clave && !CLAVES[r]) throw "El respaldo no tiene clave: elígelo arriba, pega su clave y vuelve al principal.";
    return [cfg(r)];
  }
  function cfg(k = PREF.prov) {
    const p = PROV[k];
    let url = p.url;
    if (k === "pc") {
      const pc = JSON.parse(localStorage.getItem("rex.pc") || "null");
      if (!pc?.llave) throw "Primero conecta tu PC (pestaña Teléfono › Conectar con mi PC).";
      // La llave va como usuario:contraseña (sale en la cabecera, no en la ruta).
      url = pc.base.replace("://", "://rex:" + encodeURIComponent(pc.llave) + "@") + "/ollama";
    }
    if (p.clave && !CLAVES[k]) throw "Pega la clave de la API.";
    const modelo = k === PREF.prov ? $("#tlModelo").value.trim() || p.modelo : PREF.modelos[k] || p.modelo;
    return { tipo: p.tipo, url, modelo, clave: CLAVES[k] || null, region: $("#tlRegion").value.trim() || null, lote: p.lote };
  }
  R.traductor = () => { try { return cfg(); } catch { return null; } }; // para la sinopsis de la ficha
  const idiomas = () => ({ origen: PREF.origen, destino: PREF.destino });

  function abrirTraductor(j) {
    tlJ = j; $("#tlJuego").textContent = j.nombre;
    $("#tlOrigen").value = PREF.origen; $("#tlDestino").value = PREF.destino;
    elegirProv(PREF.prov); ir("tlocal"); analizar();
  }
  async function analizar() {
    if (!tlJ) return;
    $("#tlAnalisis").textContent = "Leyendo el juego…";
    try {
      const a = await inv("traduccion_analizar", { carpeta: tlJ.carpeta, ...idiomas() });
      $("#tlAnalisis").textContent = `${a.unicas.toLocaleString("es")} textos distintos (${a.lineas.toLocaleString("es")} líneas). ${a.ya_traducidas.toLocaleString("es")} ya están en la memoria.` + (a.respaldo ? " El original está guardado." : "");
      $("#tlProg").style.setProperty("--p", a.unicas ? a.ya_traducidas / a.unicas : 0);
    } catch (e) { $("#tlAnalisis").textContent = String(e); }
  }
  $("#tlProbar").onclick = async () => {
    try { aviso("✓ Funciona: «" + (await inv("traduccion_probar", { cfg: cfg(), ...idiomas() })) + "»"); } catch (e) { aviso(String(e), true); }
  };
  function botones() {
    $("#tlIniciar").disabled = $("#tlPrueba").disabled = corriendo; $("#tlPausa").disabled = $("#tlCancelar").disabled = !corriendo;
    $("#tlAplicar").disabled = $("#tlDeshacer").disabled = corriendo;
    $("#tlPausa").textContent = pausa ? "▶" : "⏸";
  }
  const iniciar = async prueba => {
    // Se marca antes de pedirlo: si es corta, puede terminar antes de que conteste.
    try {
      const c = { carpeta: tlJ.carpeta, cfg: cfg(), respaldo: respaldo(), ...idiomas(), prueba: prueba || null };
      corriendo = true; pausa = false; botones(); $("#tlEstado").textContent = "Empezando…";
      await inv("traduccion_iniciar", c);
    } catch (e) { corriendo = false; botones(); $("#tlEstado").textContent = "Listo para empezar."; aviso(String(e), true); }
  };
  $("#tlIniciar").onclick = () => iniciar();
  $("#tlPrueba").onclick = () => iniciar(200);
  $("#tlPausa").onclick = () => { pausa = !pausa; inv("traduccion_pausar", { pausa }); botones(); };
  $("#tlCancelar").onclick = () => inv("traduccion_cancelar");
  $("#tlAplicar").onclick = async () => { try { aviso(await inv("traduccion_aplicar", { carpeta: tlJ.carpeta, ...idiomas() })); } catch (e) { aviso(String(e), true); } };
  $("#tlDeshacer").onclick = async () => { try { aviso(await inv("traduccion_deshacer", { carpeta: tlJ.carpeta })); analizar(); } catch (e) { aviso(String(e), true); } };
  escuchar("traduccion-progreso", p => {
    const pct = p.total ? p.hechas / p.total : 0;
    $("#tlProg").style.setProperty("--p", pct);
    const min = p.segundos_restantes != null ? ` · faltan ~${Math.ceil(p.segundos_restantes / 60)} min` : "";
    $("#tlEstado").textContent = `${Math.floor(pct * 100)} % · ${p.hechas.toLocaleString("es")} de ${p.total.toLocaleString("es")}${min}. ${p.mensaje || ""}`;
    if (p.muestras?.length) $("#tlMuestras").innerHTML = p.muestras.slice(-4).map(([o, t]) => `<div class="res" style="grid-template-columns:1fr"><code>${esc(o)}</code><span>${esc(t)}</span></div>`).join("");
    if (!p.terminado && !corriendo) { corriendo = true; botones(); } // REX se volvió a cargar a mitad de la traducción
    if (p.terminado) {
      corriendo = false; botones();
      if (p.hechas > 0) aviso("Traducción lista. Toca «Poner en el juego».");
    }
  });

  window.REX_EVENTO = (tipo, v) => { if (tipo === "vista" && v === "telefono") cargar(); };
  Object.assign(R, { locales: () => LOCALES, recargar: cargar, jugar, achicar, importar, nombreGpu, hojaPeligro, devolver });
  // Si se volvió recargando REX, el juego quedó anotado como abierto: se suelta para que las partidas se puedan poner al día.
  R.invoke("juego_cerrar").catch(() => {});
  cargar().then(() => {
    // Android cerró REX con un juego abierto (casi siempre por falta de memoria).
    const j = LOCALES.find(x => x.id === localStorage.getItem("rex.abierto"));
    localStorage.removeItem("rex.abierto");
    if (j) hoja(`<h2>REX se cerró con «${esc(j.nombre)}» abierto</h2>
      <p class="ayuda">Suele pasar cuando al celular se le acaba la memoria. Cierra las otras apps y sigue desde tu última partida guardada${j.motor === "renpy" ? " (mira también las automáticas, en Cargar)" : ""}.</p>
      <button class="b primario ancho" data-a="abrir">▶ Seguir jugando</button>`, a => a === "abrir" && jugar(j.id));
    const id = localStorage.getItem("rex.jugado"); if (!id) return;
    localStorage.removeItem("rex.jugado"); window.REX_ENLACE?.despues(id);
  });
  botones();
})();
