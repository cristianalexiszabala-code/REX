// REX en el teléfono · partidas de los motores que guardan DENTRO del navegador (v0.39).
// EasyRPG (2000/2003) y Ren'Py Web guardan en IndexedDB (IDBFS de Emscripten); mkxp-z (XP/VX/VX Ace)
// solo en la memoria: con entrarFS/vigilarFS su carpeta se copia a la del juego.
// Aquí se copian a la carpeta del juego, con el mismo nombre que en el PC, y al revés: así se pueden
// pasar al PC y seguir allí. Se usa en dos sitios:
//  - entrar.html (antes de abrir el juego): REXPartidas.entrar() pone al día los dos lados;
//  - rex-shim.js (jugando): REXPartidas.vigilar() saca cada partida nueva a los pocos segundos.
// Firmado: CAZU
window.REXPartidas = (() => {
  "use strict";
  const J = window.REX_JUEGO || {}, C = J.idb?.bd ? J.idb : null; // { bd, sub, patron, pre }
  const raiz = "/" + J.id + "/__rex/";
  // Ren'Py repite cada partida en «sync/»: esa copia no cuenta.
  // Todos los juegos Ren'Py comparten la base: solo valen las de la carpeta de ESTE (si no se pudo leer
  // del juego, se aprende la primera vez que guarda).
  const APRENDIDA = "rex.idb." + J.id;
  if (C && C.sub === null) try { C.sub = localStorage.getItem(APRENDIDA); } catch {}
  const es = k => C && (C.sub === null || k.startsWith(C.bd + C.sub + "/")) && !/\/sync\/[^/]*$/.test(k) && new RegExp(C.patron, "i").test(nombre(k));
  const nombre = k => String(k).split("/").pop();
  const pedir = r => new Promise((ok, mal) => { r.onsuccess = () => ok(r.result); r.onerror = () => mal(r.error); });
  const abrir = () => new Promise((ok, mal) => {
    const r = indexedDB.open(C.bd, 21); // la misma versión que usa Emscripten
    r.onupgradeneeded = () => {
      const s = r.result.objectStoreNames.contains("FILE_DATA") ? r.transaction.objectStore("FILE_DATA") : r.result.createObjectStore("FILE_DATA");
      if (!s.indexNames.contains("timestamp")) s.createIndex("timestamp", "timestamp", { unique: false });
    };
    r.onsuccess = () => { r.result.onversionchange = () => r.result.close(); ok(r.result); };
    r.onerror = () => mal(r.error); r.onblocked = () => mal(new Error("ocupado"));
  });
  // Solo claves y fechas (sin leer el contenido): barato para mirar cada pocos segundos.
  const claves = bd => new Promise((ok, mal) => {
    const l = [], r = bd.transaction("FILE_DATA").objectStore("FILE_DATA").index("timestamp").openKeyCursor();
    r.onsuccess = () => { const c = r.result; if (!c) return ok(l); l.push([String(c.primaryKey), +new Date(c.key)]); c.continue(); };
    r.onerror = () => mal(r.error);
  });
  const b64 = u => { let s = ""; for (let i = 0; i < u.length; i += 0x8000) s += String.fromCharCode.apply(null, u.subarray(i, i + 0x8000)); return btoa(s).replace(/\+/g, "-").replace(/\//g, "_").replace(/=+$/, ""); };
  // En Android el WebView no deja pasar el cuerpo de un POST a la app: va por trozos en la dirección.
  async function sacar(rel, u8, m) {
    const T = 30000, total = Math.max(1, Math.ceil(u8.length / T)), r = b64(new TextEncoder().encode(rel));
    for (let i = 0; i < total; i++) {
      const x = await fetch(`${raiz}poner/${i}/${total}/${m}/${r}/${b64(u8.subarray(i * T, (i + 1) * T))}`, { cache: "no-store" });
      if (!x.ok) throw new Error("no se pudo guardar " + rel);
    }
  }
  const visto = new Map();
  async function sacarNuevas(bd, saltar) {
    let n = 0;
    for (const [k, t] of await claves(bd)) {
      if (!es(k) || (visto.get(k) || 0) >= t || saltar?.(k, t)) continue;
      const v = await pedir(bd.transaction("FILE_DATA").objectStore("FILE_DATA").get(k));
      if (!v?.contents?.length) continue;
      await sacar(C.pre + nombre(k), new Uint8Array(v.contents.buffer, v.contents.byteOffset, v.contents.byteLength), t);
      visto.set(k, t); n++;
      if (C.sub === null) try { C.sub = k.slice(C.bd.length, k.lastIndexOf("/")); localStorage.setItem(APRENDIDA, C.sub); } catch {}
    }
    return n;
  }
  /** Antes de abrir el juego: lo más nuevo de cada partida queda en los dos sitios. */
  async function entrar() {
    if (!C) return;
    const disco = await (await fetch(raiz + "partidas.json", { cache: "no-store" })).json(); // [{r, m}]
    const bd = await abrir();
    try {
      const l = await claves(bd), porNombre = new Map(l.filter(([k]) => es(k)).map(([k, t]) => [nombre(k).toLowerCase(), [k, t]]));
      const m = new Map(disco.map(p => [nombre(p.r).toLowerCase(), p.m]));
      // 2 s de margen: la fecha del archivo se guarda con menos detalle.
      if (C.sub !== null) await sacarNuevas(bd, (k, t) => (m.get(nombre(k).toLowerCase()) || 0) + 2000 >= t);
      const dir = C.sub === null ? null : C.bd + C.sub;
      const faltan = disco.filter(p => { const x = porNombre.get(nombre(p.r).toLowerCase()); return !x || p.m > x[1] + 2000; });
      if (faltan.length && dir === null) return "Para ver aquí tus partidas del PC: guarda una vez en este juego, sal y vuelve a entrar.";
      for (const p of faltan) {
        const x = porNombre.get(nombre(p.r).toLowerCase());
        const u8 = new Uint8Array(await (await fetch(raiz + "partida/" + p.r.split("/").map(encodeURIComponent).join("/"), { cache: "no-store" })).arrayBuffer());
        if (!u8.length) continue;
        const tx = bd.transaction("FILE_DATA", "readwrite"), s = tx.objectStore("FILE_DATA");
        // IDBFS crea primero las carpetas: tienen que estar.
        const partes = dir.slice(C.bd.length).split("/").filter(Boolean);
        for (let i = 0, d = C.bd; i < partes.length; i++) { d += "/" + partes[i]; if (!l.some(([k]) => k === d)) s.put({ timestamp: new Date(p.m), mode: 16895 }, d); }
        s.put({ timestamp: new Date(p.m), mode: 33206, contents: u8 }, x ? x[0] : dir + "/" + nombre(p.r));
        await new Promise((ok, mal) => { tx.oncomplete = ok; tx.onerror = tx.onabort = () => mal(tx.error); });
      }
    } finally { bd.close(); }
  }
  /** Mientras se juega: cada partida nueva sale a la carpeta del juego. */
  function vigilar() {
    if (!C) return;
    const inicio = Date.now(); let trabajando = false;
    const mirar = async () => {
      if (trabajando) return; trabajando = true;
      try {
        const bases = await (indexedDB.databases?.() ?? [{ name: C.bd }]);
        if (!bases.some(b => b.name === C.bd)) return;
        const bd = await abrir();
        try { if (await sacarNuevas(bd, (k, t) => t < inicio - 1000)) window.REX_AVISAR?.({ op: "partida" }); } finally { bd.close(); }
      } catch (e) { console.warn("[REX] partidas:", e); } finally { trabajando = false; }
    };
    setInterval(() => document.hidden || mirar(), 4000);
    document.addEventListener("visibilitychange", mirar);
    addEventListener("pagehide", mirar);
    window.REX_SACAR_PARTIDAS = mirar;
  }
  /* ---- mkxp-z: el motor deja sus archivos en <base>/mkxp-z/Saves/<título>/ ---- */
  const pasar = async (FS, d, f) => { for (const n of FS.readdir(d)) { if (n === "." || n === "..") continue; const p = d + "/" + n, s = FS.stat(p); if ((s.mode & 61440) === 16384) await pasar(FS, p, f); else await f(p, s); } };
  const firmas = new Map(), firma = u => { let h = u.length; for (let i = 0; i < u.length; i++) h = (Math.imul(h, 31) + u[i]) | 0; return h; };
  async function entrarFS(FS, base) {
    const dir = base + J.idb.sub;
    try {
      const l = await (await fetch(raiz + "partidas.json", { cache: "no-store" })).json();
      FS.mkdirTree(dir);
      for (const p of l) {
        const u8 = new Uint8Array(await (await fetch(raiz + "partida/" + p.r.split("/").map(encodeURIComponent).join("/"), { cache: "no-store" })).arrayBuffer());
        const a = dir + "/" + p.r;
        FS.mkdirTree(a.slice(0, a.lastIndexOf("/")));
        FS.writeFile(a, u8); try { FS.utime(a, p.m, p.m); } catch {}
        firmas.set(a, firma(u8));
      }
    } catch (e) { console.warn("[REX] partidas:", e); }
  }
  // Kirikiri: { dir: "<juego>/savedata", pre: "savedata/" } → savedata/data1.kdt
  function vigilarFS(FS, base, propio) {
    let ocupado = false; const marcas = new Map();
    const mirar = async () => {
      if (ocupado) return; ocupado = true;
      try {
        const saves = propio ? propio.dir : base + "/mkxp-z/Saves";
        try { FS.stat(saves); } catch { return; } // el motor aún no la crea
        await pasar(FS, saves, async (p, s) => {
          if (propio && (!propio.hondo && p.slice(saves.length + 1).includes("/") || /\.(log|exe|dll)$/i.test(p))) return;
          // Leer todas las partidas cada 2 segundos trababa el juego: solo las que cambiaron de fecha o de tamaño.
          const marca = +new Date(s.mtime) + ":" + s.size;
          if (marcas.get(p) === marca) return;
          const u8 = FS.readFile(p), h = firma(u8);
          if (!u8.length || firmas.get(p) === h) { marcas.set(p, marca); return; }
          // <saves>/<título>/Save01.rvdata2 → Save01.rvdata2
          const rel = p.slice(saves.length + 1);
          await sacar(propio ? propio.pre + rel : rel.split("/").slice(1).join("/"), u8, Date.now());
          firmas.set(p, h); marcas.set(p, marca);
        });
      } catch (e) { console.warn("[REX] partidas:", e); } finally { ocupado = false; }
    };
    setInterval(mirar, 2000);
    document.addEventListener("visibilitychange", mirar); addEventListener("pagehide", mirar);
    window.REX_SACAR_PARTIDAS = mirar;
  }
  return { entrar, vigilar, entrarFS, vigilarFS };
})();
