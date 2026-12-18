// REX · Copyright (C) 2026 CAZU · Licencia GPL-3.0-or-later (ver LICENSE).
// REX Consola (prototipo v0.37): tarjeta en «Abrir juego» para bajar núcleos y jugar ROMs propias.
"use strict";
(() => {
  const pag = document.getElementById("pag-motores");
  if (!pag) return;
  const t = document.createElement("div");
  t.className = "tarjeta"; t.id = "rexConsola"; t.style.marginTop = "16px";
  t.innerHTML = `<h2>Consolas</h2>
    <p class="ayuda">Juega tus ROMs de consola (NES, SNES, Game Boy, GBA, Mega Drive, PS1, DS). REX no trae juegos ni BIOS: pones los tuyos.
    Teclas: flechas, Z/X/A/S, Q/W, Enter = Start, F5 guardar, F9 cargar, Espacio = rápido, Esc = salir. 🎮 Mandos USB o Bluetooth: cada mando es un jugador (hasta 4), se pueden conectar con el juego abierto.</p>
    <div id="consolaLista" class="ayuda">Cargando…</div>
    <button class="btn" id="consolaJugar" style="margin-top:10px">Jugar una ROM…</button>`;
  pag.append(t);

  async function pintar() {
    try {
      const ns = await invoke("consola_nucleos");
      $("#consolaLista").innerHTML = ns.map(n => `<div style="display:flex;gap:8px;align-items:center;margin:4px 0">
        <span style="flex:1">${esc(n.consola)} <small>(.${n.extensiones.map(esc).join(", .")})${n.bios ? " · necesita BIOS" : ""}</small></span>
        ${n.instalado ? "<small>✓ listo</small>" : `<button class="btn" data-bajar="${esc(n.id)}">Bajar</button>`}</div>`).join("");
    } catch (e) { $("#consolaLista").textContent = String(e); }
  }
  t.addEventListener("click", async ev => {
    const id = ev.target.dataset?.bajar;
    if (!id) return;
    ev.target.disabled = true; ev.target.textContent = "Bajando…";
    try { await invoke("consola_bajar", { id }); aviso("Núcleo listo"); } catch (e) { aviso(String(e), "#f55"); }
    pintar();
  });
  $("#consolaJugar").addEventListener("click", async () => {
    try {
      const rom = await TAURI.dialog.open({ title: "Elige la ROM", filters: [{ name: "ROMs de consola",
        extensions: ["nes", "fds", "sfc", "smc", "gb", "gbc", "gba", "md", "gen", "smd", "sms", "gg", "cue", "chd", "pbp", "m3u", "nds"] }] });
      if (rom) await invoke("consola_jugar", { rom, nucleo: null });
    } catch (e) { aviso(String(e), "#f55"); }
  });
  pintar();
})();
