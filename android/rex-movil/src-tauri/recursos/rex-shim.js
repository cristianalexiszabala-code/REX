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
  window.REX_AVISAR = avisar;

  /* ---- require de mentira (solo lo mínimo que piden los plugins) ---- */
  const path = {
    sep: "/",
    join: (...p) => p.filter(Boolean).join("/").replace(/\/+/g, "/"),
    dirname: p => String(p).replace(/\/[^/]*$/, "") || ".",
    basename: (p, ext) => { let b = String(p).split("/").pop(); if (ext && b.endsWith(ext)) b = b.slice(0, -ext.length); return b; },
    extname: p => (String(p).match(/\.[^./]*$/) || [""])[0],
    resolve: (...p) => path.join(...p),
  };
  const fs = {
    existsSync: () => false,
    readFileSync: () => { throw new Error("REX: este plugin pide leer archivos con NW.js"); },
    writeFileSync: () => {},
    mkdirSync: () => {},
    readdirSync: () => [],
    unlinkSync: () => {},
    statSync: () => ({ isDirectory: () => false, isFile: () => false }),
  };
  const ventana = { on() {}, close() {}, maximize() {}, enterFullscreen() {}, leaveFullscreen() {}, showDevTools() {}, focus() {}, setAlwaysOnTop() {} };
  const nwgui = { Window: { get: () => ventana }, App: { quit() { avisar({ op: "salir" }); }, argv: [] }, Shell: { openExternal() {} } };
  window.require = function (m) {
    const r = { fs, path, "nw.gui": nwgui, os: { platform: () => "android", homedir: () => "/" }, child_process: { exec() {} } }[m];
    if (r) return r;
    // Archivos (./x.js) y Electron: fallar como Node. Tyrano hace try{$=require("./tyrano/libs/jquery…")}
    // y con {} perdía jQuery: ningún juego Tyrano arrancaba.
    if (/^[./]|\.js$/i.test(m) || m === "electron") throw new Error("Cannot find module '" + m + "'");
    console.warn("[REX] un plugin pidió require('" + m + "'), que no existe en el teléfono");
    return {};
  };
  window.nw = undefined;
  // Plugins de RPG Maker que leen process.platform/env/mainModule: «process is not defined» y pantalla
  // negra. Se da un process de mentira SOLO en MV/MZ, y Utils.isNwjs() se fuerza a false más abajo
  // (si no, el juego se creería NW.js). Tyrano no: con process + require se cree NW.js.
  const esRPG = /^rpgmaker-m[vz]$/.test(J.motor || "");
  if (esRPG && typeof window.process === "undefined") {
    window.process = { platform: "android", env: {}, argv: [], versions: {}, execPath: "/", mainModule: { filename: "/index.html" },
      cwd: () => "/", on() {}, once() {}, exit() { avisar({ op: "salir" }); }, nextTick: (f, ...a) => queueMicrotask(() => f(...a)) };
  }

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
    window.requestAnimationFrame = cb => {
      const id = siguiente++;
      const paso = t => {
        // Varios dibujos en el mismo cuadro se dejan pasar juntos.
        if (t !== cuadro) {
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
    st.textContent = (estirado ? `${LIENZOS}{position:fixed!important;inset:0!important;margin:0!important;width:100vw!important;height:100vh!important;max-width:none!important;max-height:none!important}` : "")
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
    if (d.op === "vista") vista(d);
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
  let finListo = !window.REX_FIN, menuListo = !window.REX_MENU, utilsListo = !esRPG;
  const correr = (f, que) => { try { f(); } catch (e) { avisar({ op: "error", texto: "REX " + que + ": " + (e && e.message || e) }); } };
  const revisar = () => {
    // Ojo: el navegador ya trae un "StorageManager" propio; el de RPG Maker tiene isLocalMode.
    if (!finListo && window.StorageManager && typeof window.StorageManager.isLocalMode === "function") { finListo = true; correr(window.REX_FIN, "partidas"); }
    if (!menuListo && window.SceneManager && window.Game_Player && document.body) { menuListo = true; correr(window.REX_MENU, "menú"); }
    if (!utilsListo && window.Utils && typeof window.Utils.isNwjs === "function") { utilsListo = true; window.Utils.isNwjs = () => false; }
    if (finListo && menuListo && utilsListo) document.removeEventListener("load", alCargar, true);
  };
  const alCargar = e => { if (e.target && e.target.tagName === "SCRIPT") revisar(); };
  if (!finListo || !menuListo || !utilsListo) {
    document.addEventListener("load", alCargar, true);
    addEventListener("load", revisar);
  }

  /* ---- errores visibles para REX (sin cerrar el juego) ---- */
  addEventListener("error", e => avisar({ op: "error", texto: String(e.message || e.error || "error").slice(0, 300) }));
})();
