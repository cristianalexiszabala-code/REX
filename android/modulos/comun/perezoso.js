// REX en el teléfono · piezas comunes de los motores compilados (Kirikiri, AliceSoft).
//  · REXPerezoso(FS, base, archivos): el juego NO se copia a la memoria; cada archivo se lee por
//    trozos cuando el motor lo pide.
//  · REXDosDedos(lienzo): dos dedos = clic derecho del PC.
// Firmado: CAZU
window.REXPerezoso = (FS, JUEGO, archivos) => {
  "use strict";
  const T = 1 << 18, TOPE = 192; // trozos de 256 KB, 48 MB como mucho
  const trozos = new Map();
  // Lectura inmediata (el motor no sabe esperar). En la página, una petición así solo da texto:
  // con «x-user-defined» cada letra es un byte.
  function pedir(url) {
    const x = new XMLHttpRequest();
    x.open("GET", url, false);
    x.overrideMimeType("text/plain; charset=x-user-defined");
    x.send();
    if (x.status !== 200) throw new Error("no se pudo leer " + decodeURIComponent(url));
    // El servidor antepone un 0: si el trozo empezara con una marca UTF-8/UTF-16, el navegador se la saltaría.
    const t = x.responseText, u = new Uint8Array(t.length - 1);
    for (let i = 0; i < u.length; i++) u[i] = t.charCodeAt(i + 1);
    return u;
  }
  const meter = (k, u) => { if (trozos.size >= TOPE) trozos.delete(trozos.keys().next().value); trozos.set(k, u); };
  const dir = (a, n) => `${a.url}?r=${n * T}-${Math.min((n + 1) * T, a.b) - 1}`;
  // El trozo que sigue se pide sin esperar: la música y las escenas se leen en orden, y así el juego no se traba.
  const yendo = new Set();
  function adelantar(a, n) {
    const k = a.url + "#" + n;
    if (n * T >= a.b || yendo.size > 3 || trozos.has(k) || yendo.has(k)) return;
    yendo.add(k);
    fetch(dir(a, n)).then(r => (r.ok ? r.arrayBuffer() : null)).then(b => { if (b && !trozos.has(k)) meter(k, new Uint8Array(b, 1)); }).catch(() => {}).finally(() => yendo.delete(k));
  }
  function trozo(a, n) {
    const k = a.url + "#" + n;
    let u = trozos.get(k);
    if (u) trozos.delete(k);
    else u = pedir(dir(a, n));
    meter(k, u);
    if (a.n === n - 1 || a.n === n) adelantar(a, n + 1); // va en orden
    a.n = n;
    return u;
  }
  function poner(a) {
    const MEM = FS.filesystems.MEMFS, ruta = JUEGO + "/" + a.r;
    FS.mkdirTree(ruta.slice(0, ruta.lastIndexOf("/")));
    const nodo = FS.create(ruta, 0o666), base = nodo.stream_ops, nops = nodo.node_ops;
    a.url = "juego/" + a.r.split("/").map(encodeURIComponent).join("/");
    nodo.usedBytes = a.b; nodo.contents = null;
    const traer = () => { if (!nodo.rex) return; nodo.rex = null; const u = new Uint8Array(a.b); for (let p = 0; p < a.b; p += T) u.set(trozo(a, p / T), p); nodo.contents = u; nodo.usedBytes = a.b; };
    nodo.rex = a;
    nodo.node_ops = { ...nops, setattr(n, at) { if (at.size === 0) nodo.rex = null; else if (at.size !== undefined) traer(); return nops.setattr(n, at); } };
    nodo.stream_ops = {
      ...base,
      read(s, buf, off, len, pos) {
        if (!nodo.rex) return base.read(s, buf, off, len, pos);
        const total = Math.max(0, Math.min(len, a.b - pos));
        for (let h = 0; h < total;) {
          const p = pos + h, u = trozo(a, Math.floor(p / T)), d = p % T, c = Math.min(u.length - d, total - h);
          if (c <= 0) throw new FS.ErrnoError(29);
          buf.set(u.subarray(d, d + c), off + h);
          h += c;
        }
        return total;
      },
      write(...x) { traer(); return base.write(...x); },
      mmap(...x) { traer(); return base.mmap(...x); },
    };
  }
  FS.mkdirTree(JUEGO);
  for (const a of archivos) poner(a);
};
window.REXDosDedos = lienzo => {
  "use strict";
  // Dos dedos = clic derecho del PC (el menú de casi todas las novelas). El primer dedo espera
  // 80 ms por si llega el segundo: si no, el juego también avanzaría una línea.
  let espera = null, tragar = false;
  const soltar = () => { if (!espera) return; const e = espera.e; clearTimeout(espera.t); espera = null; lienzo.dispatchEvent(new TouchEvent("touchstart", { bubbles: true, cancelable: true, touches: [...e.touches], targetTouches: [...e.targetTouches], changedTouches: [...e.changedTouches] })); };
  const parar = e => { if (e.cancelable) e.preventDefault(); e.stopImmediatePropagation(); };
  lienzo.addEventListener("touchstart", e => {
    if (!e.isTrusted) return;
    if (tragar) return parar(e);
    if (e.touches.length === 1) { parar(e); espera = { e, t: setTimeout(soltar, 80) }; return; }
    if (!espera) return;
    clearTimeout(espera.t); espera = null; tragar = true; parar(e);
    const o = { bubbles: true, cancelable: true, clientX: e.touches[0].clientX, clientY: e.touches[0].clientY };
    lienzo.dispatchEvent(new MouseEvent("mousemove", o));
    lienzo.dispatchEvent(new MouseEvent("mousedown", { ...o, button: 2, buttons: 2 }));
    setTimeout(() => lienzo.dispatchEvent(new MouseEvent("mouseup", { ...o, button: 2 })), 60);
  }, { capture: true, passive: false });
  lienzo.addEventListener("touchmove", e => { if (tragar) return parar(e); soltar(); }, { capture: true, passive: false });
  for (const n of ["touchend", "touchcancel"]) lienzo.addEventListener(n, e => {
    if (tragar) { if (!e.touches.length) tragar = false; return parar(e); }
    soltar();
  }, { capture: true, passive: false });
};
