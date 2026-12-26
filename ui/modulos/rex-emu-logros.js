// REX · Copyright (C) 2026 CAZU · Licencia GPL-3.0-or-later (ver LICENSE).
// Lo jugado en los emuladores cuenta igual que lo demás: minutos, racha, misiones, huellas y los logros de consola.
// Lo avisa emu_juego.rs con el evento «emu». Los logros están en rex-premios.js (emu-ps1, emu-psp…).
"use strict";
(() => {
  let consola = "";
  function evento({ payload: e }) {
    if (e.evento === "listo") {
      invoke("emu_abierto").then(j => {
        if (!j) return;
        consola = j.consola;
        window.RexPremios?.juegoAbierto({ id: "emu:" + j.id, motor: j.consola.toUpperCase() });
        window.RexContar?.("juego");
      }).catch(() => {});
    }
    if (e.evento === "fin") {
      const m = e.abrio ? Math.floor((e.segundos || 0) / 60) : 0;
      if (m) { window.RexContar?.("minutos", m); window.RexPremios?.evento("emu-" + (e.consola || consola), m); }
      window.RexPremios?.juegoAbierto(null);
    }
  }
  window.RexEmuLogros = { evento };
  if (window.TAURI ?? (typeof TAURI !== "undefined" && TAURI)) TAURI.event.listen("emu", evento);
})();
