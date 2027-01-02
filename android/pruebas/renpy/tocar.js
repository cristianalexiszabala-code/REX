// Juega un juego Ren'Py dentro de REX en el Android emulado, tocando la pantalla como el jugador.
// Uso: node tocar.js <archivo.zip ya copiado a Descargas> <etiqueta>. Los dedos son «adb shell input»;
// CDP (devtools del WebView) solo sirve para saber dónde tocar y qué se ve. Firmado: CAZU
const { execFileSync } = require("child_process");
const crypto = require("crypto");
const fs = require("fs");

const P = "com.cazu.rex.movil", zip = process.argv[2], tag = process.argv[3], NOMBRE = zip.replace(/\.zip$/, "");
const adb = (...a) => execFileSync("adb", a, { maxBuffer: 64 << 20, encoding: "buffer" });
const sh = c => { try { return adb("shell", c).toString(); } catch (e) { return String(e.stdout || ""); } };
const dormir = ms => new Promise(r => setTimeout(r, ms));
const fallos = [], muestras = [], tiempos = {}, consola = [], errores = [];
let salidas = 0; // veces que Ren'Py Web se cerró
const fallo = m => { fallos.push(m); console.log(`::error::[${tag}] ${m}`); };
const foto = n => { try { fs.writeFileSync(`/tmp/c/${tag}_${n}.png`, adb("exec-out", "screencap", "-p")); } catch {} };

/* ---------------- CDP ---------------- */
let ws, sec = 0, pid = "";
const espera = new Map(), contextos = new Map();
async function conectar() {
  let pag;
  for (let i = 0; i < 60 && !pag; i++) {
    // Con el emulador recién arrancado, REX puede tardar en abrir o volver a abrirse con otro número de proceso.
    const p = sh(`pidof ${P}`).trim();
    if (p !== pid) { console.log(`[${tag}] proceso de REX: ${p || "ninguno"} (${i} s)`); pid = p; if (p) adb("forward", "tcp:9222", `localabstract:webview_devtools_remote_${p}`); }
    if (!p && i % 15 === 14) console.log(`[${tag}] ` + sh(`am start -W -n ${P}/.MainActivity`).replace(/\s+/g, " "));
    try { pag = (await (await fetch("http://127.0.0.1:9222/json")).json()).find(p => p.type === "page" && /tauri/.test(p.url)); } catch {}
    if (!pag) await dormir(1000);
  }
  if (!pag) throw new Error("no hay página de REX en devtools");
  ws = new WebSocket(pag.webSocketDebuggerUrl);
  await new Promise((ok, mal) => { ws.onopen = ok; ws.onerror = () => mal(new Error("devtools no abre")); });
  ws.onmessage = e => {
    const m = JSON.parse(e.data);
    if (m.id) return espera.get(m.id)?.(m);
    const p = m.params;
    if (m.method === "Runtime.executionContextCreated") contextos.set(p.context.id, p.context);
    if (m.method === "Runtime.executionContextDestroyed") contextos.delete(p.executionContextId);
    if (m.method === "Runtime.executionContextsCleared") contextos.clear();
    let linea = "";
    if (m.method === "Runtime.consoleAPICalled") linea = p.args.map(a => a.value ?? a.description ?? "").join(" ").slice(0, 2000);
    if (m.method === "Runtime.exceptionThrown") linea = "EXCEPCIÓN " + (p.exceptionDetails.exception?.description || p.exceptionDetails.text).slice(0, 2000);
    if (!linea || /^(# |import )/.test(linea)) return; // el motor lista cada módulo que carga: tapa los errores
    if (/RenPyWeb: quit/.test(linea)) salidas++;
    if (/Traceback|Error\b|Exception|EXCEPCIÓN|File "/.test(linea) && errores.length < 80) errores.push(linea);
    consola.push(linea);
    if (consola.length > 300) consola.shift();
  };
  await cdp("Runtime.enable");
}
function cdp(method, params = {}) {
  return new Promise((ok, mal) => {
    const id = ++sec, t = setTimeout(() => { espera.delete(id); mal(new Error("el WebView no contesta (" + method + ")")); }, 20000);
    espera.set(id, m => { clearTimeout(t); espera.delete(id); m.error ? mal(new Error(m.error.message)) : ok(m.result); });
    ws.send(JSON.stringify({ id, method, params }));
  });
}
async function ev(expr, contextId) {
  const r = await cdp("Runtime.evaluate", { expression: expr, returnByValue: true, awaitPromise: true, ...(contextId ? { contextId } : {}) });
  if (r.exceptionDetails) throw new Error(r.exceptionDetails.exception?.description || r.exceptionDetails.text);
  return r.result.value;
}
// La página del juego va en un iframe de otro origen.
async function enJuego(expr) {
  const c = [...contextos.values()].reverse().find(c => c.origin.includes("rexjuego") && c.auxData?.isDefault);
  if (!c) return null;
  try { return await ev(expr, c.id); } catch { return null; }
}
const estado = () => enJuego("window.REXP || null");

/* ---------------- dedos ---------------- */
let barra = 0; // alto de la barra de estado cuando REX no está en pantalla completa
async function punto(x, y) {
  const v = await ev("({d: devicePixelRatio, h: innerHeight})");
  const alto = +sh("wm size").match(/\d+x(\d+)/)[1];
  const dy = v.h * v.d >= alto - 4 ? 0 : barra;
  return [Math.round(x * v.d), Math.round(y * v.d + dy)];
}
async function tocarXY(x, y) { const [a, b] = await punto(x, y); sh(`input tap ${a} ${b}`); }
// Centro del primer elemento visible de `sel` que de verdad recibiría el toque (nada encima).
const centro = sel => ev(`(() => { let tapa = null; for (const e of document.querySelectorAll(${JSON.stringify(sel)})) {
  let r = e.getBoundingClientRect(); if (!r.width || !r.height || getComputedStyle(e).visibility === "hidden") continue;
  if (r.top < 0 || r.bottom > innerHeight) { e.scrollIntoView({ block: "center" }); r = e.getBoundingClientRect(); }
  const x = r.x + r.width / 2, y = r.y + r.height / 2, t = document.elementFromPoint(x, y);
  if (t && (t === e || e.contains(t))) return [x, y];
  if (t && !t.closest("dialog")) e.scrollIntoView({ block: "center" }); // quedó bajo la barra de pestañas: se desplaza y se mira otra vez
  tapa = tapa || { tapa: t ? t.outerHTML.slice(0, 160) : "fuera de la pantalla" };
} return tapa; })()`);
async function tocar(sel, seg = 30) {
  let ultimo;
  for (const fin = Date.now() + seg * 1000; Date.now() < fin; await dormir(700)) {
    const antes = await centro(sel); await dormir(400);
    const c = await centro(sel);
    // Todavía se está moviendo (hojas que entran, listas que cambian): se espera a que quede quieto.
    if (Array.isArray(c) && (!Array.isArray(antes) || Math.hypot(c[0] - antes[0], c[1] - antes[1]) > 2)) continue;
    if (Array.isArray(c)) { await tocarXY(...c); await dormir(600); return true; }
    ultimo = c;
    // Avisos de primera vez (tutorial, regalos de fiesta…): se cierran como lo haría el jugador.
    if (c?.tapa) {
      await dormir(600);
      const x = await ev(`(() => { const b = [...document.querySelectorAll("button")].find(b => !b.closest(".local") && getComputedStyle(b).visibility !== "hidden" && /^(✕|×|Cerrar|Saltar|Omitir|Ahora no|Luego|Entendido|Listo)/.test((b.textContent || b.getAttribute("aria-label") || "").trim()) && b.getBoundingClientRect().width);
        if (!b) return null; const r = b.getBoundingClientRect(); return [r.x + r.width / 2, r.y + r.height / 2]; })()`);
      if (x) await tocarXY(...x);
    }
  }
  console.log("no pude tocar", sel, JSON.stringify(ultimo));
  return false;
}
// Selector de archivos de Android (no es de REX): se busca por su texto. El del Android 11 emulado ignora los toques (igual en la prueba de Unity): ahí se importa por la orden de REX.
function tocarAndroid(re) {
  sh("uiautomator dump /sdcard/u.xml");
  const xml = sh("cat /sdcard/u.xml");
  for (const n of xml.match(/<node [^>]*>/g) || []) {
    const t = (n.match(/ text="([^"]*)"/) || [])[1] + "|" + (n.match(/content-desc="([^"]*)"/) || [])[1];
    const b = n.match(/bounds="\[(\d+),(\d+)\]\[(\d+),(\d+)\]"/);
    if (b && re.test(t) && !/Preview|Vista previa/.test(t)) { console.log("toco en Android", n.replace(/ (?:index|package|resource-id|checkable|checked|focusable|focused|scrollable|long-clickable|password|NAF)="[^"]*"/g, "")); const x = (+b[1] + +b[3]) >> 1, y = (+b[2] + +b[4]) >> 1; sh(`input tap ${x} ${y}`); return true; }
  }
  return false;
}

/* ---------------- memoria y capturas ---------------- */
// Por /proc y no con «dumpsys meminfo»: en Android 14 dumpsys tumba el proceso aislado del WebView (y con él, REX).
const pss = p => p ? Math.round(+((sh(`cat /proc/${p}/smaps_rollup`).match(/^Pss:\s+(\d+)/m) || [])[1] || 0) / 1024) : 0;
const render = () => (sh("ps -A -o PID,NAME").match(/(\d+)\s+\S*(?:webview|chrome)\S*:sandboxed_process\S*/) || [])[1] || "";
let t0 = Date.now(), ultimaMuestra = 0, fase = "";
function medir(ya) {
  if (!ya && Date.now() - ultimaMuestra < 15000) return;
  ultimaMuestra = Date.now();
  const m = { s: Math.round((Date.now() - t0) / 1000), fase, app: pss(sh(`pidof ${P}`).trim()), web: pss(render()) };
  muestras.push(m); console.log(`[${tag}] t=${m.s}s ${m.fase}: app ${m.app} MB, webview ${m.web} MB`);
}
let renderPid = "";
function vivo() {
  if (sh(`pidof ${P}`).trim() !== pid) throw new Error("el proceso de REX murió");
  const r = render();
  if (renderPid && r !== renderPid) throw new Error(`el proceso del WebView murió (${renderPid} → ${r || "ninguno"})`);
}
// Huella de la pantalla sin la franja de arriba (reloj de Android).
function huella() {
  const b = adb("exec-out", "screencap");
  return crypto.createHash("md5").update(b.subarray(16 + Math.floor((b.length - 16) / 10))).digest("hex");
}

/* ---------------- recorrido ---------------- */
async function hastaElMenu(nombre, jugar) {
  const ini = Date.now();
  let bajar = 0, visto = "", preparo = false, quieto = 0;
  const salidasAntes = salidas;
  for (;;) {
    const e = await estado();
    if (e?.menu && e.focos.length) break;
    const c = await centro('[data-a="bajar"]');
    if (Array.isArray(c) && Date.now() - bajar > 15000) { console.log(`[${tag}] toco «Bajar y jugar»`); foto("pieza"); await tocarXY(...c); bajar = Date.now(); }
    const msg = await ev('[document.querySelector("#impMsg.msg")?.textContent, document.querySelector("#impMsg.mal")?.textContent, document.querySelector("#visor")?.hidden]');
    if (msg[1]) { foto("error"); throw new Error("REX dice: " + msg[1]); }
    if (salidas > salidasAntes) { foto("se_cerro"); throw new Error("el juego arrancó y Ren'Py se cerró solo antes de llegar al menú"); }
    if (/Preparando/.test(msg[0])) preparo = true;
    // Terminó de preparar y sigue en la lista: se anota el fallo y se toca Jugar otra vez, como haría el jugador.
    quieto = preparo && !msg[0] && msg[2] ? quieto || Date.now() : 0;
    if (quieto && Date.now() - quieto > 15000) {
      fallo("tras preparar, el juego no se abre solo: hubo que tocar Jugar otra vez"); foto("sin_abrir");
      preparo = false; quieto = 0;
      if (!await tocar(jugar)) throw new Error("no encuentro el botón Jugar de la tarjeta");
    }
    if (msg[0] && msg[0] !== visto) { visto = msg[0]; console.log(`[${tag}] +${Math.round((Date.now() - ini) / 1000)}s REX: ${visto}`); }
    if (Date.now() - ini > 600000) { foto("no_llega"); throw new Error(`${nombre}: en 10 min no apareció el menú del juego (visor ${msg[2] ? "cerrado" : "abierto"})`); }
    vivo(); medir(); await dormir(1000);
  }
  return Math.round((Date.now() - ini) / 100) / 10;
}
// Coordenadas del juego (1280x720…) → CSS de REX.
async function delJuego(vx, vy, e) {
  const c = await enJuego('(r => [r.x, r.y, r.width, r.height])(document.querySelector("canvas").getBoundingClientRect())');
  const f = await ev('(r => [r.x, r.y])(document.querySelector("#juegoMarco").getBoundingClientRect())');
  const k = Math.min(c[2] / e.ancho, c[3] / e.alto);
  return [f[0] + c[0] + (c[2] - e.ancho * k) / 2 + vx * k, f[1] + c[1] + (c[3] - e.alto * k) / 2 + vy * k];
}
async function avanzar(segundos) {
  const textos = new Set();
  let n = 0, antes = { h: huella(), t: (await estado())?.texto };
  for (const fin = Date.now() + segundos * 1000; Date.now() < fin; ) {
    const e = await estado();
    if (!e) throw new Error("la página del juego desapareció");
    await tocarXY(...await delJuego(e.ancho / 2, e.alto * 0.4, e));
    await dormir(1200);
    const t = (await estado())?.texto;
    if (t) textos.add(t);
    if (++n % 10 === 0) {
      const ahora = { h: huella(), t };
      if (ahora.h === antes.h) throw new Error("la pantalla quedó igual tras 10 toques");
      if (ahora.t === antes.t) throw new Error("el texto no avanzó en 10 toques: " + ahora.t);
      antes = ahora;
    }
    vivo(); medir();
  }
  console.log(`[${tag}] ${n} toques, ${textos.size} textos distintos`);
  if (textos.size < Math.min(5, Math.max(2, Math.ceil(n / 2)))) throw new Error("casi no avanzó el texto");
}
// Barras de Android (notificaciones y navegación): jugando no se ven, fuera del juego sí.
async function barras(cuando, visibles) {
  let l = [];
  for (let i = 0; i < 4; i++) {
    l = [...new Set(sh("dumpsys window").split("\n").filter(x => /InsetsSource\b.*(STATUS_BAR|NAVIGATION_BAR|statusBars|navigationBars).*visible=/.test(x)).map(x => x.trim()))];
    if (l.length && l.some(x => /visible=true/.test(x)) === visibles) return console.log(`[${tag}] barras ${visibles ? "visibles" : "escondidas"}: ${cuando}`);
    await dormir(2000);
  }
  fallo(`barras de Android ${visibles ? "escondidas" : "a la vista"} ${cuando}: ${l.join(" ; ").slice(0, 500)}`);
}
async function volverAlFrente() {
  const antes = (await estado())?.t;
  sh("input keyevent HOME"); await dormir(10000);
  sh(`am start -W -n ${P}/.MainActivity --activity-reorder-to-front`); await dormir(5000);
  vivo(); foto("4_vuelve");
  const e = await estado();
  if (!e || !(e.t > antes)) throw new Error("tras volver del fondo el juego no sigue (no late)");
  await barras("al volver del fondo", false);
  // Bajar la cortina de notificaciones y cerrarla quita y devuelve el foco.
  sh("cmd statusbar expand-notifications"); await dormir(3000); sh("cmd statusbar collapse"); await dormir(4000);
  await barras("tras abrir y cerrar las notificaciones", false);
  await avanzar(20);
}
async function salir() {
  // La lista del ⋯ se cierra sola a los 5 s y en el emulador lento cada orden de adb tarda más que eso:
  // los dos toques van en una sola orden.
  // Cerrado, el menú está corrido fuera de la pantalla: se mide dentro de él, que abierto queda pegado a la izquierda.
  const medio = sel => ev(`(b => { const r = b.getBoundingClientRect(); return [r.x - b.closest(".visorMenu").getBoundingClientRect().x + r.width / 2, r.y + r.height / 2]; })(document.querySelector(${JSON.stringify(sel)}))`);
  for (let i = 0; !await ev(`!!document.querySelector('[data-a="salir"]')`); i++) {
    if (i === 4) { foto("menu"); throw new Error("no encuentro «Salir»"); }
    const asa = await centro('#visorBotones [data-v="abrir"]');
    if (!Array.isArray(asa)) { await dormir(1000); continue; }
    const a = await punto(...asa), b = await punto(...await medio('#visorBotones .visorMenu [data-v="salir"]'));
    sh(`input tap ${a[0]} ${a[1]}; sleep 1; input tap ${b[0]} ${b[1]}`); await dormir(6000);
  }
  if (!await tocar('[data-a="salir"]')) throw new Error("no encuentro «Salir» en la hoja");
  for (let i = 0; i < 20; i++) { if (await ev('document.querySelector("#visor").hidden')) return; await dormir(500); }
  throw new Error("REX no salió del juego");
}

// El botón atrás de verdad: cierra la hoja, vuelve a «Teléfono», avisa y solo sale con el segundo toque; REX sigue vivo detrás.
async function atras() {
  const enRex = () => sh("dumpsys window | grep mCurrentFocus").includes(P), antes = sh(`pidof ${P}`).trim();
  const paso = t => console.log(`[${tag}] botón atrás: ${t} · emulador ${sh("getprop sys.boot_completed").trim() === "1" ? "vivo" : "CAÍDO"}`);
  const pulsar = async t => { sh("input keyevent BACK"); await dormir(4000); paso(t); };
  paso("empieza");
  await ev('document.querySelectorAll("dialog[open]").forEach(d => d.close()), REX.ir("biblioteca"), 1'); await dormir(2000); paso("en Biblioteca");
  await ev('REX.hoja("<h2>Prueba</h2>", () => {}), 1'); await dormir(2000); paso("con la hoja abierta");
  await pulsar("cerrar la hoja");
  const abierta = await ev('!!document.querySelector("dialog[open]")');
  if (abierta || !enRex()) {
    foto("atras_hoja");
    throw new Error(`atrás en la hoja: ${abierta ? "sigue abierta" : "se cerró"}; delante está «${sh("dumpsys window | grep mCurrentFocus").trim()}»`);
  }
  await pulsar("volver a Teléfono");
  if (await ev('document.querySelector(".vista.activa").dataset.vista') !== "telefono" || !enRex()) throw new Error("no volvió a Teléfono");
  await pulsar("el aviso");
  if (!enRex()) throw new Error("salió de REX con un solo toque");
  sh("input keyevent BACK; sleep 1; input keyevent BACK"); await dormir(4000); paso("salir con dos toques");
  if (enRex()) throw new Error("no salió con dos toques");
  sh(`am start -W -n ${P}/.MainActivity`); await dormir(4000);
  if (!enRex() || sh(`pidof ${P}`).trim() !== antes) throw new Error("REX no seguía vivo al volver");
  console.log(`[${tag}] botón atrás: bien`);
}

// En Android 13 emulado, abrir «Jugar» tumbaba el emulador entero (su gráfica por software). Va al final para saber si es el vidrio o la pestaña.
async function pestanaJugar() {
  const vivo = () => sh("getprop sys.boot_completed").trim() === "1" ? "vivo" : "CAÍDO";
  for (const [como, js] of [["sin vidrio", 'document.body.classList.remove("rxm-cristal")'], ["con vidrio", 'document.body.classList.add("rxm-cristal")']]) {
    await ev(js + ', REX.ir("jugar"), 1'); await dormir(6000);
    console.log(`[${tag}] pestaña Jugar ${como}: emulador ${vivo()}`);
    await ev('REX.ir("telefono"), 1'); await dormir(1500);
  }
}

async function importar() {
  const hay = () => ev(`window.__TAURI__.core.invoke("juegos_lista").then(l => l.find(j => j.nombre.includes(${JSON.stringify(NOMBRE)}))?.id || "")`);
  let como = "«Agregar juego» y el selector de Android";
  if (await tocar('#pestanas [data-ir="telefono"]') && await tocar("#btnImportar")) {
    await dormir(4000);
    const re = new RegExp(NOMBRE);
    const enRex = () => sh("dumpsys window | grep mCurrentFocus").includes(P);
    // La lista del selector se acomoda al cargar y un toque puede perderse: se insiste hasta que se cierre.
    const elegir = async () => { for (let i = 0; i < 5; i++) { if (!tocarAndroid(re)) return i > 0 && enRex(); await dormir(3000); if (enRex()) return true; } return false; };
    if (!await elegir()) { if (tocarAndroid(/Show roots|Mostrar ra/)) { await dormir(2000); tocarAndroid(/Downloads|Descargas/); await dormir(3000); } if (!await elegir()) como = ""; }
    if (!como) { foto("selector"); for (let i = 0; i < 3 && !enRex(); i++) { sh("input keyevent BACK"); await dormir(1500); } }
  } else como = "";
  if (!como) {
    como = "invoke juego_importar (no encontré el archivo en el selector)";
    sh(`mkdir -p /data/data/${P}/files && cp /sdcard/Download/${zip} /data/data/${P}/files/ && chown -R $(stat -c %u /data/data/${P}):$(stat -c %g /data/data/${P}) /data/data/${P}/files && restorecon -R /data/data/${P}/files`);
    await ev(`window.__TAURI__.core.invoke("juego_importar", {ruta: "/data/data/${P}/files/${zip}", unity: false}).catch(e => String(e)), 1`);
  }
  let id = "";
  for (let i = 0; i < 300 && !(id = await hay()); i++) await dormir(1000);
  if (!id) { foto("no_importa"); throw new Error("no se importó: " + await ev('document.querySelector("#impMsg").textContent')); }
  sh(`rm -f /data/data/${P}/files/${zip}`);
  console.log(`[${tag}] importado con ${como}, id ${id}`);
  // Si se importó por invoke, la lista de la pantalla no se enteró.
  if (como.startsWith("invoke")) { await ev("location.reload()"); await dormir(5000); await tocar('#pestanas [data-ir="telefono"]'); }
  return id;
}

(async () => {
  try {
    sh("logcat -c");
    sh(`am force-stop ${P}`); await dormir(1000);
    sh(`am start -W -n ${P}/.MainActivity`); await dormir(8000);
    await conectar();
    sh("uiautomator dump /sdcard/u.xml");
    barra = +((sh("cat /sdcard/u.xml").match(/class="android.webkit.WebView"[^>]*bounds="\[\d+,(\d+)\]/) || [])[1] || 0);
    foto("0_rex");
    fase = "botón atrás"; await atras();
    fase = "importar"; const id = await importar(); medir(true);
    const jugar = `.local[data-id="${id}"] .jugar`;
    for (const vez of ["primera", "segunda"]) {
      fase = `abrir (${vez})`; t0 = vez === "primera" ? Date.now() : t0; renderPid = "";
      if (!await tocar(jugar)) throw new Error("no encuentro el botón Jugar de la tarjeta");
      tiempos[vez] = await hastaElMenu(vez, jugar);
      console.log(`[${tag}] ${vez} vez: ${tiempos[vez]} s de Jugar al menú`);
      renderPid = render(); medir(true); foto(vez === "primera" ? "1_menu" : "6_menu_otra_vez");
      if (vez === "segunda") break;
      fase = "Start";
      let e = await estado();
      // Start = el botón de más arriba de la columna izquierda.
      const f = e.focos.filter(f => f[2] < e.ancho / 2 && f[3] < e.alto / 4).sort((a, b) => a[1] - b[1])[0];
      for (let i = 0; i < 2 && (await estado())?.menu; i++) { await tocarXY(...await delJuego(f[0] + f[2] / 2, f[1] + f[3] / 2, e)); await dormir(8000); }
      e = await estado();
      if (!e || e.menu) { foto("start"); throw new Error("Start no responde"); }
      foto("2_jugando"); await barras("jugando", false);
      fase = "jugar 3 min"; await avanzar(180); foto("3_a_los_3_min");
      fase = "fondo y volver"; await volverAlFrente();
      fase = "salir"; await salir(); await dormir(4000); foto("5_fuera"); await barras("al salir del juego", true); medir(true);
    }
    fase = "pestaña Jugar"; await pestanaJugar();
  } catch (e) {
    fallo(`${fase}: ${e.message}`); foto("fallo");
  }
  const log = sh("logcat -d -v brief");
  const deRex = l => l.includes(`(${String(pid).padStart(5)})`);
  // «UiAutomation» es la herramienta de la prueba (uiautomator dump), no REX.
  const malas = log.split("\n").filter(l => !/FATAL EXCEPTION: UiAutomation/.test(l)).filter(l => /FATAL EXCEPTION|Fatal signal|Render process gone|RenderProcessGone/i.test(l) || (deRex(l) && /java\.lang\.\w*Exception/.test(l)));
  if (malas.length) fallo("logcat: " + malas.slice(0, 5).join(" | "));
  if (fallos.length) {
    console.log("--- errores en la consola ---\n" + errores.join("\n"));
    console.log("--- consola del WebView ---\n" + consola.slice(-60).join("\n"));
    console.log("--- cierres nativos ---\n" + sh("logcat -d -b crash -v brief").split("\n").filter(l => !/crashpad/.test(l) && (!/#\d\d pc/.test(l) || /#[01]\d pc/.test(l))).map(l => l.replace(/\/data\/app\S+\//, "").slice(0, 260)).slice(0, 110).join("\n"));
    console.log("--- logcat ---\n" + log.split("\n").filter(l => /lowmemory|am_kill|am_crash|FATAL|AndroidRuntime|DEBUG|libc|chromium|Tauri|RustStd|cazu/i.test(l)).slice(-80).join("\n"));
  }
  const max = k => Math.max(0, ...muestras.map(m => m[k]));
  const tabla = [`| ${tag} | s | fase | app MB | webview MB |`, "|---|---|---|---|---|", ...muestras.map(m => `| | ${m.s} | ${m.fase} | ${m.app} | ${m.web} |`)].join("\n");
  const resumen = `| ${tag} | ${tiempos.primera ?? "—"} | ${tiempos.segunda ?? "—"} | ${max("app")} | ${max("web")} | ${fallos.join("; ") || "bien"} |\n`;
  console.log(tabla);
  fs.appendFileSync("/tmp/resumen.md", resumen);
  ws?.close();
  process.exit(fallos.length ? 1 : 0);
})();
