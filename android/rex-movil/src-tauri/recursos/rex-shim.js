// REX en el teléfono · se carga ANTES que el juego (lo pone REX dentro de index.html).
// Hace que un juego de PC (NW.js) funcione en el navegador del teléfono:
// - un "require" de mentira para plugins que piden fs/path/nw.gui (sin "process",
//   así el juego no se cree NW.js y usa el modo navegador);
// - el sonido arranca con el primer toque;
// - habla con REX (la ventana de afuera) para guardar partidas y abrir el menú.
// Firmado: CAZU
(() => {
  "use strict";
  const J = window.REX_JUEGO || {};
  const avisar = m => { try { parent.postMessage(Object.assign({ rex: true, id: J.id }, m), "*"); } catch {} };
  // El juego no debe llenar el historial: si lo hace, «atrás» de Android se queda dentro del juego
  // y nunca llega a REX (no se podía salir). pushState pasa a ser replaceState.
  try { if (parent !== self) history.pushState = function (d, t, u) { return history.replaceState(d, t, u); }; } catch {}
  window.REX_AVISAR = avisar;

  /* ---- Node/NW.js de mentira: lo que piden los plugins hechos para PC ----
     Pedido de Qol: general, para que corran los juegos parecidos sin arreglos uno por uno.
     - fs lee los archivos del juego de verdad (pedido síncrono al servidor de REX) y lo que el
       juego escribe queda en el teléfono (localStorage); readdirSync no puede listar: [].
     - path, os, child_process, Buffer, process y global con lo que suelen usar los plugins. */
  const norm = p => {
    const abs = String(p).startsWith("/"), out = [];
    String(p).split("/").forEach(s => { if (s === "..") out.pop(); else if (s && s !== ".") out.push(s); });
    return (abs ? "/" : "") + out.join("/") || (abs ? "/" : ".");
  };
  const path = {
    sep: "/", delimiter: ":",
    normalize: norm,
    join: (...p) => norm(p.filter(x => x !== "" && x != null).join("/")),
    resolve: (...p) => { let r = ""; p.forEach(x => { x = String(x); r = x.startsWith("/") ? x : r + "/" + x; }); return norm("/" + r); },
    dirname: p => { const s = String(p).replace(/\/+$/, ""); const i = s.lastIndexOf("/"); return i < 0 ? "." : i === 0 ? "/" : s.slice(0, i); },
    basename: (p, ext) => { let b = String(p).replace(/\/+$/, "").split("/").pop(); if (ext && b.endsWith(ext)) b = b.slice(0, -ext.length); return b; },
    extname: p => (String(p).split("/").pop().match(/.(\.[^.]*)$/) || ["", ""])[1],
    isAbsolute: p => String(p).startsWith("/"),
    relative: (a, b) => { const x = norm(a).split("/").filter(Boolean), y = norm(b).split("/").filter(Boolean); let i = 0; while (i < x.length && x[i] === y[i]) i++; return [...x.slice(i).map(() => ".."), ...y.slice(i)].join("/"); },
    parse: p => { const base = path.basename(p), ext = path.extname(p); return { root: String(p).startsWith("/") ? "/" : "", dir: path.dirname(p), base, ext, name: base.slice(0, base.length - ext.length) }; },
    format: o => (o.dir ? o.dir + "/" : "") + (o.base || (o.name || "") + (o.ext || "")),
  };
  path.posix = path;
  const texto = new TextDecoder();
  // Un "Buffer" sencillo: Uint8Array con toString("utf8" | "base64" | "binary").
  const buf = u8 => {
    u8.toString = enc => {
      if (enc === "base64") { let s = ""; for (let i = 0; i < u8.length; i += 0x8000) s += String.fromCharCode.apply(null, u8.subarray(i, i + 0x8000)); return btoa(s); }
      if (enc === "binary" || enc === "latin1") { let s = ""; for (let i = 0; i < u8.length; i++) s += String.fromCharCode(u8[i]); return s; }
      return texto.decode(u8);
    };
    return u8;
  };
  const Buffer = {
    from: (x, enc) => {
      if (typeof x !== "string") return buf(new Uint8Array(x.buffer ? x.buffer.slice(x.byteOffset || 0, (x.byteOffset || 0) + x.byteLength) : x));
      if (enc === "base64") { const b = atob(x); const u = new Uint8Array(b.length); for (let i = 0; i < b.length; i++) u[i] = b.charCodeAt(i); return buf(u); }
      return buf(new TextEncoder().encode(x));
    },
    alloc: n => buf(new Uint8Array(n)),
    isBuffer: x => x instanceof Uint8Array,
    concat: l => { const u = new Uint8Array(l.reduce((t, x) => t + x.length, 0)); let o = 0; l.forEach(x => { u.set(x, o); o += x.length; }); return buf(u); },
    byteLength: s => new TextEncoder().encode(String(s)).length,
  };
  // Ruta de PC → dirección del juego (process.cwd() es "/", así "/data/x.json" = data/x.json del juego).
  const url = p => new URL(String(p).replace(/\\/g, "/").replace(/^file:\/+/, "/").replace(/^\/+/, "").replace(/^(\.\/)+/, ""), location.href).href;
  const CLAVE = "rex.fs." + (J.id || "") + ":";
  const escrito = p => { try { return localStorage.getItem(CLAVE + norm(p)); } catch { return null; } };
  const sinArchivo = p => Object.assign(new Error("ENOENT: no such file or directory, open '" + p + "'"), { code: "ENOENT", errno: -2, path: p });
  const visto = new Map();
  const leer = (p, enc) => {
    enc = typeof enc === "object" && enc ? enc.encoding : enc;
    const w = escrito(p);
    if (w !== null) { const b = Buffer.from(w, "base64"); return enc ? b.toString(enc) : b; }
    const x = new XMLHttpRequest();
    x.open("GET", url(p), false);
    x.overrideMimeType("text/plain; charset=x-user-defined");
    try { x.send(); } catch { throw sinArchivo(p); }
    if (x.status !== 200) { visto.set(url(p), false); throw sinArchivo(p); }
    const s = x.responseText, u = new Uint8Array(s.length);
    for (let i = 0; i < s.length; i++) u[i] = s.charCodeAt(i) & 0xff;
    return enc ? buf(u).toString(enc) : buf(u);
  };
  const hayArchivo = p => {
    if (escrito(p) !== null) return true;
    const u = url(p);
    if (!visto.has(u)) { const x = new XMLHttpRequest(); x.open("HEAD", u, false); try { x.send(); visto.set(u, x.status === 200); } catch { visto.set(u, false); } }
    return visto.get(u);
  };
  // Carpetas: REX las lista en «__rex/ls?d=…» (galerías, bancos de imágenes y otros plugins que recorren carpetas).
  const carpetas = new Map();
  const listar = p => {
    const d = norm(String(p).replace(/\\/g, "/").replace(/^file:\/+/, "/").replace(/^\/+/, "")).replace(/^\.$/, "");
    if (!carpetas.has(d)) {
      const x = new XMLHttpRequest(); x.open("GET", "/" + J.id + "/__rex/ls?d=" + encodeURIComponent(d), false);
      try { x.send(); carpetas.set(d, x.status === 200 ? JSON.parse(x.responseText) : null); } catch { carpetas.set(d, null); }
    }
    return carpetas.get(d);
  };
  const existe = p => hayArchivo(p) || !!listar(p);
  const escribir = (p, d) => { try { localStorage.setItem(CLAVE + norm(p), (typeof d === "string" ? Buffer.from(d) : Buffer.from(d)).toString("base64")); } catch {} };
  const cb = f => (...a) => { const c = typeof a[a.length - 1] === "function" ? a.pop() : null; let r, e = null; try { r = f(...a); } catch (x) { e = x; } if (c) setTimeout(() => c(e, r)); };
  const pr = f => (...a) => new Promise((ok, mal) => { try { ok(f(...a)); } catch (e) { mal(e); } });
  const stat = p => {
    const dir = !hayArchivo(p) && !!listar(p);
    if (!dir && !hayArchivo(p)) throw sinArchivo(p);
    return { isDirectory: () => dir, isFile: () => !dir, isSymbolicLink: () => false, size: 0, mtime: new Date(), mtimeMs: Date.now() };
  };
  const leerCarpeta = (p, o) => {
    const l = listar(p); if (!l) throw sinArchivo(p);
    return o && o.withFileTypes ? l.map(e => ({ name: e.n, isDirectory: () => e.d, isFile: () => !e.d })) : l.map(e => e.n);
  };
  const quitar = p => { try { localStorage.removeItem(CLAVE + norm(p)); } catch {} };
  const fs = {
    existsSync: existe, readFileSync: leer, writeFileSync: escribir, appendFileSync: (p, d) => escribir(p, (escrito(p) !== null ? leer(p, "utf8") : "") + d),
    mkdirSync() {}, readdirSync: leerCarpeta, unlinkSync: quitar, rmSync: quitar, statSync: stat, lstatSync: stat, accessSync: p => { stat(p); },
    copyFileSync: (a, b) => escribir(b, leer(a)), renameSync: (a, b) => { escribir(b, leer(a)); quitar(a); },
    exists: (p, c) => setTimeout(() => c(existe(p))),
    constants: { F_OK: 0, R_OK: 4, W_OK: 2, X_OK: 1 },
  };
  ["readFile", "writeFile", "appendFile", "mkdir", "readdir", "unlink", "stat", "lstat", "access", "copyFile", "rename"].forEach(n => { fs[n] = cb(fs[n + "Sync"]); });
  fs.promises = {};
  ["readFile", "writeFile", "appendFile", "mkdir", "readdir", "unlink", "stat", "lstat", "access", "copyFile", "rename"].forEach(n => { fs.promises[n] = pr(fs[n + "Sync"]); });
  const ventana = { on() {}, removeListener() {}, close() {}, maximize() {}, minimize() {}, restore() {}, enterFullscreen() {}, leaveFullscreen() {}, toggleFullscreen() {}, showDevTools() {}, focus() {}, setAlwaysOnTop() {}, resizeTo() {}, moveTo() {}, isFullscreen: false, width: innerWidth, height: innerHeight, title: document.title };
  const nwgui = { Window: { get: () => ventana, open() { return ventana; } }, App: { quit() { avisar({ op: "salir" }); }, closeAllWindows() { avisar({ op: "salir" }); }, argv: [], dataPath: "/", manifest: {} }, Shell: { openExternal() {}, openItem() {}, showItemInFolder() {} }, Menu: function () { return { append() {}, createMacBuiltin() {} }; }, MenuItem: function () { return {}; }, Clipboard: { get: () => ({ get: () => "", set() {} }) }, Screen: { Init() {}, screens: [], on() {} } };
  const os = { platform: () => "android", type: () => "Linux", release: () => "", arch: () => "arm64", homedir: () => "/", tmpdir: () => "/tmp", hostname: () => "telefono", EOL: "\n", cpus: () => [], totalmem: () => (navigator.deviceMemory || 4) * 1073741824, freemem: () => 1073741824, userInfo: () => ({ username: "jugador", homedir: "/" }), networkInterfaces: () => ({}) };
  const evento = () => ({ on() { return this; }, once() { return this; }, kill() {}, stdout: { on() {} }, stderr: { on() {} } });
  const child_process = { exec: cb(() => ""), execFile: cb(() => ""), execSync: () => "", spawn: evento, fork: evento };
  const MODULOS = { fs, path, os, child_process, "nw.gui": nwgui, buffer: { Buffer }, util: { format: (...a) => a.join(" "), inspect: x => JSON.stringify(x), promisify: f => (...a) => new Promise((ok, mal) => f(...a, (e, r) => (e ? mal(e) : ok(r)))) }, events: function () { return evento(); } };
  ["fs", "path", "os", "child_process", "buffer", "util", "events"].forEach(n => { MODULOS["node:" + n] = MODULOS[n]; });
  MODULOS["fs/promises"] = MODULOS["node:fs/promises"] = fs.promises;
  window.require = function (m) {
    const r = MODULOS[m];
    if (r) return r;
    // Archivos (./x.js) y Electron: fallar como Node. Tyrano hace try{$=require("./tyrano/libs/jquery…")}
    // y con {} perdía jQuery: ningún juego Tyrano arrancaba.
    if (/^[./]|\.js$/i.test(m) || m === "electron") throw new Error("Cannot find module '" + m + "'");
    console.warn("[REX] un plugin pidió require('" + m + "'), que no existe en el teléfono");
    return {};
  };
  window.nw = undefined;
  // process, global y Buffer SOLO en MV/MZ: Utils.isNwjs() se fuerza a false más abajo (si no, el juego
  // se creería NW.js). Tyrano y HTML no: con process + require se creen NW.js.
  const esRPG = /^rpgmaker-m[vz]$/.test(J.motor || "");
  if (esRPG) {
    if (typeof window.process === "undefined") {
      window.process = { platform: "android", env: {}, argv: [], versions: { node: "18.0.0" }, version: "v18.0.0", arch: "arm64", pid: 1, execPath: "/", mainModule: { filename: "/index.html" },
        cwd: () => "/", on() {}, once() {}, off() {}, removeListener() {}, emit() {}, exit() { avisar({ op: "salir" }); }, memoryUsage: () => ({ rss: 0, heapUsed: 0, heapTotal: 0 }),
        hrtime: Object.assign(t => { const n = performance.now(), s = Math.floor(n / 1000), ns = Math.floor((n % 1000) * 1e6); return t ? [s - t[0], ns - t[1]] : [s, ns]; }, { bigint: () => BigInt(Math.floor(performance.now() * 1e6)) }),
        nextTick: (f, ...a) => queueMicrotask(() => f(...a)) };
    }
    if (typeof window.global === "undefined") window.global = window;
    if (typeof window.Buffer === "undefined") window.Buffer = Buffer;
  }

  /* ---- Tyrano: partidas ----
     En el teléfono van a localStorage, que es el MISMO para todos los juegos (dos juegos con el
     projectID de fábrica se pisaban). Al entrar se ponen las de este juego y las nuevas salen a su
     carpeta como «<clave>.sav», igual que en el PC. */
  if (J.motor === "tyrano") {
    const es = k => /_(sf|tyrano_data|tyrano_quick_save|tyrano_auto_save)$/.test(k);
    const mias = () => Object.keys(localStorage).filter(es);
    const enDisco = Object.assign({}, window.REX_PARTIDAS);
    try {
      const de = localStorage.getItem("rex.tyrano.de");
      if (de && de !== J.id) mias().forEach(k => localStorage.removeItem(k));
      if (de) for (const a in enDisco) localStorage.setItem(a.slice(0, -4), enDisco[a]);
      else for (const a in enDisco) if (localStorage.getItem(a.slice(0, -4)) === null) localStorage.setItem(a.slice(0, -4), enDisco[a]);
      localStorage.setItem("rex.tyrano.de", J.id);
    } catch {}
    const sacar = () => { try { for (const k of mias()) {
      let v = localStorage.getItem(k);
      // «webstorage_compress» guarda comprimido; en el PC va sin comprimir (Tyrano lee los dos).
      if (v && !/^[\x20-\x7e]*$/.test(v)) v = window.LZString?.decompress(v) || "";
      if (!v || enDisco[k + ".sav"] === v) continue;
      enDisco[k + ".sav"] = v; avisar({ op: "guardar", archivo: k + ".sav", datos: v, callado: !/_(tyrano_data|quick_save)$/.test(k) });
    } } catch {} };
    setInterval(sacar, 3000);
    document.addEventListener("visibilitychange", sacar);
    window.REX_SACAR_PARTIDAS = sacar;
  }

  /* ---- contador de FPS y temperatura, como el de las consolas (pedido de Qol) ----
     Cuenta los cuadros en que el juego de verdad dibujó algo, no los de la pantalla. La temperatura la
     da REX (la de la batería). Apagado no cuesta nada. Se arrastra con el dedo y se queda ahí. */
  const pedirCuadro = window.requestAnimationFrame.bind(window);
  let contador = null;
  const contar = si => {
    if (!si) { if (contador) { contador.vivo = false; contador.caja.remove(); contador = null; } return; }
    if (contador || !document.body) return;
    const caja = document.createElement("div"), yo = contador = { caja, vivo: true };
    caja.id = "rex-contador";
    caja.style.cssText = "position:fixed;z-index:2147483000;padding:2px 7px;border-radius:8px;background:rgba(18,10,28,.6);color:#efe6ff;font:600 11px/1.4 system-ui,sans-serif;white-space:nowrap;touch-action:none;user-select:none;-webkit-user-select:none;will-change:transform";
    let sitio = [.58, .01]; // de fábrica, arriba y fuera del ⋯ (izquierda), del ✕ (derecha) y de los botones
    try { sitio = JSON.parse(localStorage.getItem("rex.contador")) || sitio; } catch {}
    const poner = () => { caja.style.left = Math.max(2, Math.min(innerWidth - caja.offsetWidth - 2, sitio[0] * innerWidth)) + "px"; caja.style.top = Math.max(2, Math.min(innerHeight - caja.offsetHeight - 2, sitio[1] * innerHeight)) + "px"; };
    let dedo = null;
    const mover = e => {
      e.stopPropagation(); if (e.cancelable) e.preventDefault(); // el juego no debe leerlo como un toque suyo
      if (e.type === "pointerdown") { const r = caja.getBoundingClientRect(); dedo = [e.clientX - r.left, e.clientY - r.top]; try { caja.setPointerCapture(e.pointerId); } catch {} }
      else if (e.type === "pointermove" && dedo) { sitio = [(e.clientX - dedo[0]) / innerWidth, (e.clientY - dedo[1]) / innerHeight]; poner(); }
      else if (/up|cancel/.test(e.type) && dedo) { dedo = null; try { localStorage.setItem("rex.contador", JSON.stringify(sitio)); } catch {} }
    };
    ["pointerdown", "pointermove", "pointerup", "pointercancel", "touchstart", "touchmove", "touchend", "mousedown", "mousemove", "mouseup", "click"].forEach(t => caja.addEventListener(t, mover, { passive: false }));
    document.body.appendChild(caja);
    // Marcas en el dibujo: una sola vez por página y solo si se enciende.
    if (!window.__rexDibujo) {
      window.__rexDibujo = { hubo: false };
      const D = window.__rexDibujo;
      [[window.WebGLRenderingContext, ["drawArrays", "drawElements", "clear"]], [window.WebGL2RenderingContext, ["drawArrays", "drawElements", "drawArraysInstanced", "drawElementsInstanced", "blitFramebuffer", "clear"]], [window.CanvasRenderingContext2D, ["drawImage", "putImageData"]]].forEach(([C, l]) => C && l.forEach(n => {
        const o = C.prototype[n]; if (o) C.prototype[n] = function () { D.hubo = true; return o.apply(this, arguments); };
      }));
    }
    let n = 0, desde = performance.now(), grados = "", vez = 0;
    const D = window.__rexDibujo;
    const paso = t => {
      if (!yo.vivo) return;
      if (D.hubo) { D.hubo = false; n++; }
      if (t - desde >= 1000) {
        caja.textContent = (ajeno === null ? Math.round(n * 1000 / (t - desde)) : ajeno) + " FPS" + grados; poner(); n = 0; desde = t;
        if (vez++ % 5 === 0 && J.id) fetch("/" + J.id + "/__rex/celular.json").then(r => r.json()).then(c => { grados = c && c.t ? " · " + Math.round(c.t) + "°" : ""; }).catch(() => {});
      }
      pedirCuadro(paso);
    };
    pedirCuadro(paso);
  };
  // RPG Maker XP/VX/VX Ace dibuja en otro hilo, que desde aquí no se ve: ese hilo cuenta y avisa cada segundo.
  let ajeno = null;
  const contarEnHilos = () => {
    const W = window.Worker, canal = "rex-fps-" + Math.random();
    new BroadcastChannel(canal).onmessage = e => { ajeno = e.data; };
    // Un cuadro = el juego pintó en su lienzo escondido y el motor lo pasó a la pantalla (framebuffer null).
    // No usa requestAnimationFrame: por eso se cuenta así.
    const extra = `;(() => { const c = new BroadcastChannel(${JSON.stringify(canal)}); let nuevo = false, n = 0, t0 = performance.now();
      for (const C of [self.WebGLRenderingContext, self.WebGL2RenderingContext]) if (C) { const o = C.prototype.bindFramebuffer; C.prototype.bindFramebuffer = function (que, b) {
        if (b) nuevo = true; else if (nuevo) { nuevo = false; n++; }
        const t = performance.now(); if (t - t0 >= 1000) { c.postMessage(Math.round(n * 1000 / (t - t0))); t0 = t; n = 0; }
        return o.apply(this, arguments); }; }
    })();`;
    window.Worker = function (u, o) {
      if (!o || o.type !== "module" || o.name !== "em-pthread") return new W(u, o);
      return new W(URL.createObjectURL(new Blob(["import " + JSON.stringify(String(u)) + extra], { type: "text/javascript" })), o);
    };
    window.Worker.prototype = W.prototype;
  };
  const conContador = !!new URLSearchParams(location.search).get("fps");
  if (conContador && /^rpgmaker-(xp|vx)/.test(J.motor || "") && window.BroadcastChannel) contarEnHilos();
  if (conContador) document.body ? contar(true) : addEventListener("DOMContentLoaded", () => contar(true));

  /* ---- velocidad: Ahorro (30 FPS), Equilibrado (60, por defecto) o Máximo (sin límite) ----
     Los teléfonos de 90/120 Hz dibujan el juego hasta 2 veces más de lo que hace falta.
     RPG Maker MV/MZ y EasyRPG miden el tiempo, así que el juego va a la misma velocidad:
     solo se dibuja menos (menos batería y menos calor). */
  const MODO = new URLSearchParams(location.search).get("modo") || "equilibrado";
  const FPS = { ahorro: 30, equilibrado: 60 }[MODO] || 0;
  if (FPS) {
    const pedir = window.requestAnimationFrame.bind(window);
    const quitar = window.cancelAnimationFrame.bind(window);
    const periodo = 1000 / FPS, margen = 2; // margen para no perder cuadros por milisegundos
    const vivos = new Map(); // nuestro id -> id del navegador
    // "meta" avanza de periodo en periodo (no salta al tiempo real): así en pantallas de 90 Hz
    // salen 60 cuadros y no 45 como antes.
    let meta = -1e9, cuadro = -1, siguiente = 1;
    // En una pantalla de 60 Hz no hay nada que frenar, y el freno se comía un cuadro cada pocos segundos
    // (ninguna va a 60 exactos). Solo se frena si de verdad la pantalla va más rápido.
    let previo = -1e9, rapida = 0;
    window.requestAnimationFrame = cb => {
      const id = siguiente++;
      const paso = t => {
        // Varios dibujos en el mismo cuadro se dejan pasar juntos.
        if (t !== previo) { if (t - previo < 14.5) rapida = 60; else if (rapida) rapida--; previo = t; }
        if (t !== cuadro && (FPS !== 60 || rapida)) {
          if (t - meta < periodo - margen) { vivos.set(id, pedir(paso)); return; }
          meta = Math.max(meta + periodo, t - periodo); cuadro = t;
        }
        vivos.delete(id); cb(t);
      };
      vivos.set(id, pedir(paso));
      return id;
    };
    window.cancelAnimationFrame = id => { const n = vivos.get(id); if (n !== undefined) { quitar(n); vivos.delete(id); } };
  }

  /* ---- sonido: el navegador lo bloquea hasta el primer toque ---- */
  const despertar = () => {
    try { window.WebAudio?._context?.resume?.(); } catch {}
    try { window.AudioManager?._currentBgm && window.AudioManager.updateBgmParameters?.(window.AudioManager._currentBgm); } catch {}
  };
  ["pointerdown", "touchend", "keydown"].forEach(e => addEventListener(e, despertar, { capture: true, passive: true }));

  /* ---- pantalla: Estirar (sin bordes negros) y Píxeles nítidos ----
     Solo toca los lienzos del juego (MV: GameCanvas/GameVideo, MZ: gameCanvas/gameVideo,
     EasyRPG: canvas). En MV/MZ además se corrige dónde cae cada toque al estirar. */
  let estirado = false;
  const LIENZOS = "canvas#GameCanvas,canvas#UpperCanvas,video#GameVideo,canvas#gameCanvas,video#gameVideo,canvas#canvas";
  const vista = (d, intento = 0) => {
    // MZ carga el motor después: si Graphics aún no existe, se reintenta (hasta ~10 s).
    if (!window.Graphics && d.ajuste === "estirar" && intento < 20) setTimeout(() => vista(d, intento + 1), 500);
    estirado = d.ajuste === "estirar";
    let st = document.getElementById("rex-vista");
    if (!st) { st = document.createElement("style"); st.id = "rex-vista"; (document.head || document.documentElement).appendChild(st); }
    st.textContent = (estirado ? `${LIENZOS}{position:fixed!important;top:0!important;right:0!important;bottom:0!important;left:0!important;margin:0!important;width:100vw!important;height:100vh!important;max-width:none!important;max-height:none!important}` : "")
      + (d.nitido ? `${LIENZOS}{image-rendering:pixelated!important}` : "");
    const G = window.Graphics;
    if (G && typeof G.pageToCanvasX === "function" && !G.__rexToques) {
      G.__rexToques = true;
      const px = G.pageToCanvasX, py = G.pageToCanvasY;
      const lienzo = g => g._canvas || g._renderer?.view;
      G.pageToCanvasX = function (x) { const c = lienzo(this); if (!estirado || !c) return px.call(this, x); const r = c.getBoundingClientRect(); return Math.round((x - scrollX - r.left) * this._width / r.width); };
      G.pageToCanvasY = function (y) { const c = lienzo(this); if (!estirado || !c) return py.call(this, y); const r = c.getBoundingClientRect(); return Math.round((y - scrollY - r.top) * this._height / r.height); };
    }
  };

  /* ---- órdenes de REX (botones flotantes) ---- */
  addEventListener("message", e => {
    const d = e.data;
    if (!d || d.rex !== true || e.source !== parent) return;
    if (d.op === "menu") window.REXMenu ? window.REXMenu() : avisar({ op: "aviso", texto: "Este juego no tiene menú de trucos" });
    if (d.op === "atras") {
      if (window.RexMando?.atras?.()) return;   // primero se cierra lo de REX (menú, edición, teclado)
      // Igual que la tecla Escape / botón derecho: cancelar o abrir el menú del juego.
      // Chrome ignora keyCode al crear el evento (queda 0) y MV/MZ leen keyCode: se fuerza.
      const esc = tipo => {
        const ev = new KeyboardEvent(tipo, { key: "Escape", code: "Escape", keyCode: 27, which: 27, bubbles: true, cancelable: true });
        try { if (ev.keyCode !== 27) { Object.defineProperty(ev, "keyCode", { get: () => 27 }); Object.defineProperty(ev, "which", { get: () => 27 }); } } catch {}
        (document.activeElement || document.body || document).dispatchEvent(ev);
      };
      esc("keydown");
      setTimeout(() => esc("keyup"), 80);
    }
    if (d.op === "pausa") {
      try { window.WebAudio?._context?.suspend?.(); } catch {}
      // Tyrano y juegos HTML usan <audio>/<video> o Howler: también se callan.
      try { window.Howler?.mute?.(true); } catch {}
      document.querySelectorAll("audio,video").forEach(m => { if (!m.paused) { m.dataset.rexPausa = "1"; m.pause(); } });
    }
    if (d.op === "sacar") Promise.resolve(window.REX_RENPY?.autoguardar()).then(() => window.REX_SACAR_PARTIDAS?.()).then(() => avisar({ op: "sacadas" }));
    if (d.op === "vista") vista(d);
    if (d.op === "fps") contar(!!d.si);
    if (d.op === "seguir") {
      despertar();
      try { window.Howler?.mute?.(false); } catch {}
      document.querySelectorAll("[data-rex-pausa]").forEach(m => { delete m.dataset.rexPausa; m.play?.().catch?.(() => {}); });
    }
  });

  /* ---- partidas y menú de trucos: se activan cuando el motor ya existe ----
     MV pone sus scripts en index.html, pero MZ los carga desde main.js uno por uno.
     Escuchamos cada script que termina de cargar (antes que el propio juego) y
     enganchamos justo cuando aparecen StorageManager / SceneManager. */
  let finListo = !window.REX_FIN, menuListo = !window.REX_MENU, utilsListo = !esRPG, toleranteListo = !esRPG, fluidoListo = !window.REX_FLUIDO;
  /* ---- MV/MZ tolerante: un archivo que falta ya no para el juego ----
     Juegos de PC «sin archivos no usados», plugins que faltan o fuentes raras daban «Failed to load» y
     pantalla negra. Ahora: imagen que falta = transparente, sonido que falta = silencio, plugin o
     fuente que falta = se salta. Todo queda en el informe (op «falta»). Los datos (data/*.json) sí paran. */
  const PIXEL = "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNkYPhfDwAChwGA60e6kgAAAABJRU5ErkJggg==";
  const falta = (que, u) => avisar({ op: "falta", que, url: String(u || "").slice(0, 200) });
  const tolerante = () => {
    const B = window.Bitmap.prototype, onErr = B._onError;
    B._onError = function () {
      const img = this._image;
      if (img && img.src !== PIXEL) { falta("imagen", this._url || this.url || img.src); img.src = PIXEL; return; }
      return onErr.apply(this, arguments);
    };
    const A = window.AudioManager, sinError = w => { falta("sonido", w && w.url); if (w) { w._hasError = false; w._isError = false; } };
    if (typeof A.checkWebAudioError === "function") A.checkWebAudioError = w => { if (w && w.isError()) sinError(w); };
    if (typeof A.throwLoadError === "function") A.throwLoadError = sinError;
    const P = window.PluginManager;
    if (typeof P.throwLoadError === "function") P.throwLoadError = u => falta("plugin", u);
    else P.checkErrors = function () { const u = this._errorUrls && this._errorUrls.shift(); if (u) falta("plugin", u); };
    if (window.FontManager && typeof FontManager.throwLoadError === "function") FontManager.throwLoadError = f => { falta("fuente", f); FontManager._states[f] = "loaded"; };
    if (window.EffectManager && typeof EffectManager.throwLoadError === "function") EffectManager.throwLoadError = u => { falta("efecto", u); EffectManager._errorUrls = []; };
    // El error que SÍ para el juego: REX lo muestra con el motivo y «Copiar informe».
    const G = window.Graphics, pe = G.printError;
    if (typeof pe === "function") G.printError = function (nombre, mensaje, err) {
      const e = err || (nombre && nombre.stack ? nombre : null);
      avisar({ op: "fallo", nombre: String(nombre && nombre.name || nombre || ""), texto: String(mensaje || ""), pila: String(e && e.stack || "").slice(0, 1500) });
      return pe.apply(this, arguments);
    };
  };
  const correr = (f, que) => { try { f(); } catch (e) { avisar({ op: "error", texto: "REX " + que + ": " + (e && e.message || e) }); } };
  const revisar = () => {
    // Ojo: el navegador ya trae un "StorageManager" propio; el de RPG Maker tiene isLocalMode.
    if (!finListo && window.StorageManager && typeof window.StorageManager.isLocalMode === "function") { finListo = true; correr(window.REX_FIN, "partidas"); }
    if (!menuListo && window.SceneManager && window.Game_Player && document.body) { menuListo = true; correr(window.REX_MENU, "menú"); }
    if (!utilsListo && window.Utils && typeof window.Utils.isNwjs === "function") { utilsListo = true; window.Utils.isNwjs = () => false; }
    if (!toleranteListo && window.ImageManager && window.AudioManager && window.PluginManager && window.Bitmap && window.Graphics) { toleranteListo = true; correr(tolerante, "tolerante"); }
    if (!fluidoListo && window.Sprite_Character && window.SceneManager && window.Graphics && window.Bitmap) { fluidoListo = true; correr(window.REX_FLUIDO, "fluido"); }
    if (finListo && menuListo && utilsListo && toleranteListo && fluidoListo) document.removeEventListener("load", alCargar, true);
  };
  const alCargar = e => { if (e.target && e.target.tagName === "SCRIPT") revisar(); };
  if (!finListo || !menuListo || !utilsListo || !toleranteListo || !fluidoListo) {
    document.addEventListener("load", alCargar, true);
    addEventListener("load", revisar);
  }

  try { const t = sessionStorage.getItem("rex.aviso"); if (t) { sessionStorage.removeItem("rex.aviso"); avisar({ op: "aviso", texto: t }); } } catch {}

  /* ---- errores visibles para REX (sin cerrar el juego) ---- */
  addEventListener("error", e => {
    // Un archivo que no cargó (<img>, <script>, <audio>) llega aquí sin mensaje.
    if (e.target && e.target !== window) return falta("archivo", e.target.src || e.target.href);
    avisar({ op: "error", texto: String(e.message || e.error || "error").slice(0, 300), donde: String(e.filename || "").replace(location.origin, "") + ":" + (e.lineno || 0), pila: String(e.error && e.error.stack || "").slice(0, 1500) });
  }, true);
  addEventListener("unhandledrejection", e => { const r = e.reason; avisar({ op: "error", texto: "(promesa) " + String(r && r.message || r).slice(0, 300), pila: String(r && r.stack || "").slice(0, 1500) }); });
})();
