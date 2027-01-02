// REX en el teléfono · lo que Ren'Py Web necesita para aguantar juegos grandes en un celular.
// Va antes que el motor (dentro de shim.js, solo en juegos Ren'Py). Firmado: CAZU
window.REX_RENPY = (() => {
  "use strict";
  const J = window.REX_JUEGO || {}, P = window.REX_PREPARADO || {};
  const avisar = m => { try { parent.postMessage(Object.assign({ rex: true }, m), "*"); } catch {} };
  const RAM = navigator.deviceMemory || 4;
  // Megas de imágenes ya dibujadas que se guardan (Ren'Py usa 400: con eso Android cierra la app). Medido: como se abren
  // aparte y antes de hacer falta, con 64, 128 o 256 va igual de fluido; más solo gasta memoria.
  window.REX_MB = RAM <= 2 ? 64 : RAM <= 4 ? 96 : RAM <= 6 ? 128 : 160;
  const raiz = "/" + J.id + "/";
  const fs = () => window.FS || window.Module?.FS;

  // El motor de Ren'Py 8 usa «??=», que un WebView anterior a la versión 85 no lee: se quedaba cargando sin decir por qué.
  if (P.mayor === 8) try { new Function("a", "a ??= 1"); } catch {
    addEventListener("DOMContentLoaded", () => avisar({ op: "fallo", nombre: "WebView viejo", texto: navigator.userAgent, pila: "" }));
  }

  /* ---- qué está haciendo mientras abre: el motor deja la pantalla negra o avisa en inglés ---- */
  const cartel = document.createElement("div");
  cartel.style.cssText = "position:fixed;left:50%;bottom:9%;transform:translateX(-50%);z-index:50;pointer-events:none;min-width:230px;max-width:86%;padding:10px 14px;border-radius:14px;background:rgba(14,10,24,.88);color:#fff;font:600 14px system-ui,sans-serif;text-align:center";
  cartel.innerHTML = '<span></span><i style="display:block;height:6px;margin-top:8px;border-radius:6px;background:#ffffff22;overflow:hidden"><b style="display:block;height:100%;width:0;background:linear-gradient(90deg,#e8443f,#ffc24d)"></b></i>';
  const abriendo = (texto, p) => {
    if (!cartel.isConnected && document.body) document.body.appendChild(cartel);
    cartel.firstChild.textContent = texto + (p == null ? "" : " " + Math.floor(p * 100) + " %");
    cartel.lastChild.style.display = p == null ? "none" : "block";
    cartel.lastChild.firstChild.style.width = (p || 0) * 100 + "%";
  };
  const yaAbrio = () => { cartel.remove(); listoYa = true; };
  addEventListener("DOMContentLoaded", () => abriendo(P.cache ? "Abriendo el juego…" : "Abriendo el juego… la primera vez tarda más"));

  /* ---- game.zip por trozos: entero pasa dos veces por la memoria de Android y con juegos grandes la llena ---- */
  const T = 3 << 20, pedir = window.fetch.bind(window);
  window.fetch = (u, o) => {
    if (u !== "game.zip" || !P.zip) return pedir(u, o);
    let i = 0;
    const cuerpo = new ReadableStream({
      async pull(c) {
        try {
          const fin = Math.min(i + T, P.zip) - 1, r = await pedir(`game.zip?r=${i}-${fin}&v=${P.v || 0}`, { cache: "no-store" });
          const b = new Uint8Array(await r.arrayBuffer());
          if (!r.ok || b.length !== fin - i + 1) throw new Error("game.zip incompleto (" + r.status + ")");
          c.enqueue(b); i = fin + 1; if (i >= P.zip) c.close();
          i < P.zip ? abriendo("Cargando el juego…", i / P.zip) : abriendo(P.cache ? "Arrancando el juego…" : "Arrancando el juego… la primera vez tarda más");
        } catch (e) { c.error(e); }
      },
    }, { highWaterMark: 0 });
    return Promise.resolve(new Response(cuerpo, { headers: { "Content-Length": String(P.zip) } }));
  };

  /* ---- archivos con «#», «?» o «%» en el nombre: Ren'Py los pide sin codificar ---- */
  const abrir = XMLHttpRequest.prototype.open;
  XMLHttpRequest.prototype.open = function (m, u, ...r) {
    if (typeof u === "string" && u.startsWith("game/")) u = u.split("/").map(encodeURIComponent).join("/");
    return abrir.call(this, m, u, ...r);
  };

  /* ---- imágenes: se abren en otro hilo y el motor solo copia el resultado (lo usa rex_movil.rpy) ---- */
  window.REX_IMG = (() => {
    const l = new Map(), tope = Math.max(48, window.REX_MB / 3) << 20; // abiertas y sin usar
    let obrero = null, van = 0, ocupa = 0;
    const heap = () => (typeof HEAPU8 !== "undefined" && HEAPU8.length ? HEAPU8 : window.Module.HEAPU8);
    const dir = r => "game/" + r.split("/").map(encodeURIComponent).join("/");
    const fin = (r, e) => { const x = l.get(r); van--; if (x) Object.assign(x, e); if (e.b) ocupa += e.b.byteLength; I.n++; seguir(); };
    const quitar = r => { const x = l.get(r); if (x && x.b) ocupa -= x.b.byteLength; l.delete(r); };
    try {
      if (!window.OffscreenCanvas || !window.createImageBitmap) throw 0;
      const f = () => {
        let c = null, g = null;
        onmessage = async e => {
          const [r, b] = e.data;
          try {
            const m = await createImageBitmap(new Blob([b]), { colorSpaceConversion: "none" }), w = m.width, h = m.height;
            if (!c || c.width < w || c.height < h) { c = new OffscreenCanvas(w, h); g = c.getContext("2d", { willReadFrequently: true }); }
            g.clearRect(0, 0, w, h); g.drawImage(m, 0, 0); m.close();
            const d = g.getImageData(0, 0, w, h).data.buffer;
            postMessage([r, w, h, d], [d]);
          } catch (x) { postMessage([r]); }
        };
      };
      obrero = new Worker(URL.createObjectURL(new Blob(["(" + f + ")()"], { type: "text/javascript" })));
      obrero.onmessage = e => { const [r, w, h, b] = e.data; b && w < 32768 && h < 32768 ? fin(r, { e: 2, w, h, b }) : fin(r, { e: 3 }); };
      obrero.onerror = () => { obrero = null; l.forEach(x => { if (x.e === 1) x.e = 3; }); I.n++; };
    } catch { obrero = null; }
    const seguir = () => {
      if (ocupa > tope) for (const [r, x] of l) if (x.e === 2 && Date.now() - x.t > 5000) { quitar(r); if (ocupa <= tope) break; }
      for (const [r, x] of l) {
        if (van >= 2 || ocupa > tope) return;
        if (x.e !== 1 || x.va) continue;
        x.va = true; van++;
        pedir(dir(r)).then(q => { if (!q.ok) throw q.status; return q.arrayBuffer(); }).then(b => obrero.postMessage([r, b], [b])).catch(() => fin(r, { e: 3 }));
      }
    };
    // estado: 0 nadie la pidió, 1 en camino, 2 lista, 3 el navegador no pudo (la abre el motor)
    const I = {
      n: 0,
      estado: r => l.has(r) ? l.get(r).e : 0,
      pedir: r => { let x = l.get(r); if (!x) l.set(r, x = { e: obrero ? 1 : 3 }); x.t = Date.now(); seguir(); return x.e; },
      talla: r => { const x = l.get(r); return x.w * 32768 + x.h; },
      tomar: (r, en, paso) => {
        let bien = 1;
        try {
          const x = l.get(r), H = heap(), u = new Uint8Array(x.b), n = x.w * 4;
          for (let i = 0; i < x.h; i++) H.set(u.subarray(i * n, (i + 1) * n), en + i * paso);
        } catch (e) { bien = 0; }
        quitar(r); seguir(); return bien;
      },
      traer: r => {
        try {
          const x = new XMLHttpRequest(); x.open("GET", "game/" + r, false); x.overrideMimeType("text/plain; charset=x-user-defined"); x.send();
          if (x.status !== 200) return 0;
          const s = x.responseText, u = new Uint8Array(s.length); for (let i = 0; i < u.length; i++) u[i] = s.charCodeAt(i);
          fs().writeFile("/game/" + r, u, { canOwn: true }); if (l.has(r) && l.get(r).e !== 1) quitar(r); return 1;
        } catch (e) { console.log("[REX] imagen: " + e); return 0; }
      },
    };
    return I;
  })();

  /* ---- nitidez según lo que aguante la gráfica ----
     Ren'Py dibuja con todos los píxeles de la pantalla (2400x1080 o más), y en gráficas flojas cada cuadro cuesta
     demasiado. Si va lento, se dibuja con menos; si con menos no mejora, el freno es otro y se vuelve a como estaba. */
  const dens = Object.getOwnPropertyDescriptor(window, "devicePixelRatio"), pantalla = () => (dens && dens.get ? dens.get.call(window) : 1) || 1;
  const PASOS = [1, .75, .55, .4], CLAVE = "rex.nitidez." + J.id, ALTO = 480; // nunca menos de 480 de alto
  let nivel = 0, pinto = false, listoYa = false;
  try { nivel = Math.max(0, Math.min(PASOS.length - 1, +localStorage.getItem(CLAVE) || 0)); } catch {}
  const razon = n => { const d = pantalla(), alto = Math.min(innerWidth, innerHeight) || 360; return Math.min(d, Math.max(d * PASOS[n], ALTO / alto)); };
  if (dens && dens.configurable) {
    Object.defineProperty(window, "devicePixelRatio", { configurable: true, get: () => razon(nivel) });
    [window.WebGLRenderingContext, window.WebGL2RenderingContext].forEach(C => {
      const o = C && C.prototype.clear; if (o) C.prototype.clear = function () { pinto = true; return o.apply(this, arguments); };
    });
    const poner = n => { nivel = n; dispatchEvent(new Event("resize")); };
    const LENTO = new URLSearchParams(location.search).get("modo") === "ahorro" ? 45 : 28; // en Ahorro ya va a 30 FPS a propósito
    let previo = 0, seguidos = false, marcas = [], antes = 0, espera = 0;
    const vigilar = t => {
      const ms = t - previo, hubo = pinto; previo = t; pinto = false;
      // Solo cuenta lo que tardan los cuadros en los que el juego dibujó y el que sigue (la gráfica cobra ahí);
      // las paradas largas (abrir algo) son otra cosa.
      if (listoYa && (hubo || seguidos) && ms < 500 && t > espera && !document.hidden) marcas.push(ms);
      seguidos = hubo;
      if (marcas.length >= 60) {
        const med = marcas.sort((a, b) => a - b).slice(0, 56).reduce((a, x) => a + x, 0) / 56; marcas = [];
        if (antes && med > antes * .88) { // bajar no sirvió: se vuelve al anterior y no se prueba más
          poner(nivel - 1); return guardar();
        }
        antes = 0;
        if (med > LENTO && nivel < PASOS.length - 1 && razon(nivel + 1) < razon(nivel) * .95) { antes = med; espera = t + 1500; poner(nivel + 1); }
        else if (nivel) guardar();
      }
      requestAnimationFrame(vigilar);
    };
    const guardar = () => { try { localStorage.setItem(CLAVE, nivel); } catch {} };
    requestAnimationFrame(vigilar);
  }

  /* ---- Android quita los gráficos a las apps del fondo: el motor 7 mostraba un alert() y se quedaba negro ---- */
  document.addEventListener("webglcontextlost", e => { window.webglContextRestored = false; window.webglContextLost = true; e.preventDefault(); e.stopImmediatePropagation(); }, true);
  document.addEventListener("webglcontextrestored", e => {
    // Los búferes de paso de Emscripten (los dibujos que Ren'Py 8 manda sin búfer propio) y sus extensiones
    // eran de la pantalla perdida: sin rehacerlos, vuelve el texto pero las imágenes quedan en negro.
    try {
      for (const c of GL.contexts) if (c) { c.initExtensionsDone = false; GL.initExtensions(c); GL.generateTempBuffers(false, c); }
    } catch (x) { console.log("REX gráficos: " + x); }
    window.webglContextLost = false; window.webglContextRestored = true; e.stopImmediatePropagation();
  }, true);

  /* ---- música: Ren'Py la descomprime entera (4 min = 90 MB) y otra vez para repetirla: la repetición usa la misma ---- */
  const BA = window.BaseAudioContext?.prototype;
  if (BA && window.WeakRef) {
    const dec = BA.decodeAudioData, hechas = new Map();
    const huella = b => { const u = new Uint8Array(b), p = Math.max(1, u.length >> 12); let h = 0; for (let i = 0; i < u.length; i += p) h = (Math.imul(h, 31) + u[i]) | 0; return u.length + ":" + h; };
    BA.decodeAudioData = function (b, ok, mal) {
      const k = this.sampleRate + ":" + huella(b);
      let p = hechas.get(k)?.deref();
      if (!p) {
        p = dec.call(this, b); hechas.set(k, new WeakRef(p));
        // La promesa vive mientras viva su sonido (si no, el navegador la suelta antes de la repetición).
        p.then(a => { a.rexPromesa = p; }, () => hechas.delete(k));
        if (hechas.size > 60) for (const [q, w] of hechas) if (!w.deref()) hechas.delete(q);
      }
      p.then(ok || (() => {}), mal || (() => {}));
      return p;
    };
  }

  /* ---- el motor por dentro, cuando ya arrancó ---- */
  const py = c => { try { return Promise.race([window.renpy_exec?.(c), new Promise(r => setTimeout(r, 1500))]).catch(() => {}); } catch { return Promise.resolve(); } };
  let ultimo = Date.now(), jugando = false;
  // Partida automática al salir o cuando Android manda REX al fondo (puede cerrarlo sin avisar).
  const autoguardar = () => {
    if (!jugando) return Promise.resolve();
    const leido = "renpy.persistent.update(True)"; // rex_movil.rpy lo escribe solo cada 15 s
    if (Date.now() - ultimo < 20000) return py(leido);
    ultimo = Date.now();
    return py(leido + "\nrenpy.loadsave.force_autosave(take_screenshot=False, block=True)");
  };
  addEventListener("visibilitychange", () => document.hidden && autoguardar(), true);

  const b64 = u => { let s = ""; for (let i = 0; i < u.length; i += 0x8000) s += String.fromCharCode.apply(null, u.subarray(i, i + 0x8000)); return btoa(s).replace(/\+/g, "-").replace(/\//g, "_").replace(/=+$/, ""); };
  // Lo que el motor preparó en este primer arranque se guarda: los siguientes tardan cerca de la mitad.
  async function guardarCache() {
    const F = fs(), l = [];
    const rec = (d, r) => { for (const n of F.readdir(d)) { if (n[0] === ".") continue; const p = d + "/" + n, s = F.stat(p); if ((s.mode & 61440) === 16384) { if (n !== "saves") rec(p, r + n + "/"); } else if (/\.rpyb$/.test(n) || (/\.rpym?c$/.test(n) && F.readdir(d).includes(n.slice(0, -1)))) l.push([r + n, p, s.size]); } };
    rec("/game", "");
    if (!l.some(x => /bytecode/.test(x[0])) || l.reduce((a, x) => a + x[2], 0) > 24 << 20) return;
    for (const [r, p] of l) {
      const u = F.readFile(p), n = 45000, tot = Math.max(1, Math.ceil(u.length / n)), rel = b64(new TextEncoder().encode(r));
      for (let i = 0; i < tot; i++) if (!(await pedir(`${raiz}__rex/cache/${i}/${tot}/${rel}/${b64(u.subarray(i * n, (i + 1) * n))}`, { cache: "no-store" })).ok) return;
    }
    await pedir(raiz + "__rex/cache/listo", { cache: "no-store" });
  }
  const inicio = Date.now();
  // «Salir» vuelve a REX; si el motor se cerró solo mientras arrancaba, se dice el motivo.
  let abierto = 0, dicho = false;
  const termino = () => {
    if (dicho) return;
    dicho = true; yaAbrio();
    const leer = f => { try { return fs().readFile(f, { encoding: "utf8" }); } catch { return ""; } };
    const mal = abierto && Date.now() - abierto > 20000 ? "" : leer("/traceback.txt") || leer("/errors.txt") || (abierto ? "" : leer("/log.txt"));
    avisar(mal ? { op: "fallo", nombre: "Ren'Py se cerró al arrancar", texto: mal.slice(-3000), pila: "" } : { op: "salir" });
  };
  const mirar = setInterval(() => {
    const F = fs(); let log = "";
    try { log = F.readFile("/log.txt", { encoding: "utf8" }); } catch { return; }
    if (!/Interface start took/.test(log)) return;
    clearInterval(mirar); yaAbrio(); jugando = true; abierto = Date.now();
    avisar({ op: "renpy-listo", ms: Date.now() - inicio });
    try { F.unlink("/game.zip"); } catch {} // ya está desempacado: ocupaba memoria toda la partida
    if (!P.cache) setTimeout(() => guardarCache().catch(e => console.warn("[REX] caché:", e)), 6000);
  }, 700);

  addEventListener("DOMContentLoaded", () => {
    // El menú del motor (importar/exportar partidas) tapa los botones de REX, que ya pasa las partidas solo.
    const st = document.createElement("style"); st.textContent = "#ContextContainer{display:none!important}"; document.head.appendChild(st);
    // «Salir» dentro del juego dejaba «The game exited unexpectedly»: ahora vuelve a REX.
    if (window.atExit) window.atExit = termino;
    const M = window.Module; if (!M) return;
    if (!window.atExit) { // Ren'Py 7 avisa que terminó por aquí
      const estado = M.setStatus;
      M.setStatus = t => { if (t === "Bye!") termino(); return estado?.(t); };
    }
    const aborto = M.onAbort;
    M.onAbort = q => { yaAbrio(); avisar({ op: "fallo", nombre: "El motor Ren'Py se detuvo", texto: String(q || "abort"), pila: "" }); aborto?.(q); };
  });
  return { autoguardar };
})();
