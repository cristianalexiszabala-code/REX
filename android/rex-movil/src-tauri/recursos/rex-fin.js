// REX en el teléfono · se carga DESPUÉS de los scripts del juego (RPG Maker MV/MZ).
// Guarda las partidas en la carpeta save/ del juego con el MISMO nombre y formato que en
// el PC (MV: file1.rpgsave en Base64 LZString · MZ: file1.rmmzsave con zlib), así se
// pueden pasar entre PC y teléfono. Lee todo de una vez al empezar (llega en REX_PARTIDAS).
// Firmado: CAZU
(() => {
  "use strict";
  const SM = window.StorageManager;
  if (!SM || typeof SM.isLocalMode !== "function") return;
  const cache = Object.assign({}, window.REX_PARTIDAS || {});
  const avisar = window.REX_AVISAR || (() => {});
  const poner = (archivo, datos) => { cache[archivo] = datos; avisar({ op: "guardar", archivo, datos }); };
  const quitar = archivo => { delete cache[archivo]; avisar({ op: "guardar", archivo, datos: null }); };
  SM.isLocalMode = () => false;

  const esMZ = typeof SM.saveZip === "function";
  if (esMZ) {
    /* ---------- RPG Maker MZ ---------- */
    const nombre = n => n + ".rmmzsave";
    SM.exists = n => nombre(n) in cache;
    SM.saveZip = (n, zip) => { poner(nombre(n), zip); return Promise.resolve(); };
    SM.loadZip = n => (nombre(n) in cache ? Promise.resolve(cache[nombre(n)]) : Promise.reject(new Error("Savefile not found")));
    SM.remove = n => { quitar(nombre(n)); return Promise.resolve(); };
    SM.updateForageKeys = function () { this._forageKeysUpdated = true; return Promise.resolve(0); };
    SM.forageKeysUpdated = () => true;
  } else {
    /* ---------- RPG Maker MV ---------- */
    const nombre = id => (id < 0 ? "config.rpgsave" : id === 0 ? "global.rpgsave" : "file" + id + ".rpgsave");
    SM.webStorageExists = id => nombre(id) in cache;
    SM.saveToWebStorage = (id, json) => poner(nombre(id), LZString.compressToBase64(json));
    SM.loadFromWebStorage = id => (nombre(id) in cache ? LZString.decompressFromBase64(cache[nombre(id)]) : null);
    SM.removeWebStorage = id => quitar(nombre(id));
    // Las copias "bak" de MV usan localStorage: se dejan ahí (REX ya guarda .bak en disco).
    SM.backupExists = () => false;
    // Fuera de NW.js, MV esconde las partidas si el título no es idéntico (pasa al venir del PC o al
    // traducir el nombre del juego). Aquí cada juego ya tiene su propia carpeta: valen todas.
    const DM = window.DataManager;
    if (DM && typeof DM.isThisGameFile === "function") DM.isThisGameFile = function (id) { const g = this.loadGlobalInfo(); return !!(g && g[id]); };
  }
  avisar({ op: "listo", motor: esMZ ? "mz" : "mv" });
})();
