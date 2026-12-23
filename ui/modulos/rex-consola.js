// REX · Copyright (C) 2026 CAZU · Licencia GPL-3.0-or-later (ver LICENSE).
// Página «Emuladores» (v0.37): consolas dentro de REX (REX Consola + núcleos libretro)
// y emuladores aparte para PS2, PS3, PS4 y PS5 (PCSX2, RPCS3, shadPS4, Kyty).
"use strict";
(() => {
  const lista = document.getElementById("emuLista");
  if (!lista) return;
  const TECLAS = "Flechas, Z/X/A/S, Q/W, Enter = Start · F5 guardar, F9 cargar, Espacio = rápido, Esc = salir. En Nintendo DS el ratón es el lápiz. Mandos USB o Bluetooth: cada uno es un jugador (hasta 4), se pueden conectar con el juego abierto.";
  const tarjeta = (titulo, sub, cuerpo, botones) => `<div class="tarjeta"><h2>${esc(titulo)}</h2>
    <p class="ayuda">${sub}</p>${cuerpo || ""}<div style="display:flex;gap:8px;flex-wrap:wrap;margin-top:10px">${botones}</div></div>`;

  let turno = 0;
  async function pintar() {
    let html = "";
    const mio = ++turno;
    try {
      const bajando = new Set(await invoke("descargas_en_curso").catch(() => []));
      const ns = await invoke("consola_nucleos");
      for (const n of ns) {
        html += tarjeta(n.consola,
          `Dentro de REX · .${n.extensiones.map(esc).join(", .")}${n.bios ? " · necesita la BIOS de tu consola en la carpeta bios de REX" : ""}`,
          "",
          n.instalado ? `<button class="boton" data-jugar="${esc(n.id)}" data-ext="${esc(n.extensiones.join(","))}">Jugar…</button><small style="align-self:center">✓ listo</small>` + (n.bios ? '<button class="boton sec" data-bios="1">Carpeta de BIOS</button>' : "")
                      : bajando.has("nucleo-" + n.id) ? '<button class="boton sec" disabled>Bajando…</button>' : `<button class="boton sec" data-bajar="${esc(n.id)}">Bajar (unos MB)</button>`);
      }
      const es = datos = await invoke("emuladores_lista");
      for (const e of es) {
        if (e.id === "scrcpy") continue; // va en «Juegos de Android» (rex-apk.js)
        const inst = bajando.has("emulador-" + e.id) ? '<button class="boton sec" disabled>Bajando de GitHub…</button>' : e.manual ? `<button class="boton sec" data-ubicar="${esc(e.id)}">Elegir su carpeta…</button>`
                              : `<button class="boton sec" data-instalar="${esc(e.id)}">${e.propio ? "Usar el de REX" : e.instalado ? "Actualizar" : "Instalar"}</button>` +
                                (e.instalado ? "" : `<button class="boton sec" data-ubicar="${esc(e.id)}">Ya lo tengo…</button>`);
        const aviso = e.experimental ? `<p class="ayuda" style="border-left:3px solid #f5b400;padding:6px 10px;background:rgba(245,180,0,.12);border-radius:6px">⚠️ ${esc(e.experimental)}</p>` : "";
        const jugar = !e.instalado ? "" :
          (e.juegos.length ? `<button class="boton" data-ext-jugar="${esc(e.id)}" data-ext="${esc(e.juegos.join(","))}">Jugar…</button>` : "") +
          (e.abre_solo ? `<button class="boton ${e.juegos.length ? "sec" : ""}" data-abrir="${esc(e.id)}">${e.juegos.length ? "Abrir" : "Abrir " + esc(e.nombre.split(" ")[0])}</button>` : "");
        html += tarjeta(`${e.consola} — ${e.nombre}`,
          `Programa aparte, libre y gratis${e.version ? " · versión " + esc(e.version) : ""} · ${esc(e.necesita)}`,
          aviso, jugar + inst);
      }
      html += `<div class="tarjeta"><p class="ayuda">${TECLAS}</p></div>`;
    } catch (err) { html = `<div class="tarjeta"><p class="ayuda">${esc(err)}</p></div>`; }
    if (mio === turno) lista.innerHTML = html;
  }

  // Emuladores experimentales: el usuario acepta el aviso una vez (se recuerda en este equipo).
  let datos = [];
  async function aceptado(id) {
    const e = datos.find(x => x.id === id);
    if (!e?.experimental || localStorage.getItem("rex-emu-exp-" + id)) return true;
    const ok = window.RexPreguntar ? await window.RexPreguntar(`${e.nombre}: experimental`, `<p>${esc(e.experimental)}</p>`, "Entiendo, usarlo", "Cancelar") : confirm(e.experimental);
    if (ok) localStorage.setItem("rex-emu-exp-" + id, "1");
    return ok;
  }
  const elegir = ext => TAURI.dialog.open({ title: "Elige el juego", filters: [{ name: "Juegos", extensions: ext.split(",") }] });
  const ocupado = (b, t) => { b.disabled = true; b.textContent = t; };
  lista.addEventListener("click", async ev => {
    const b = ev.target.closest("button");
    if (!b) return;
    const d = b.dataset;
    const emu = d.instalar || d.ubicar || d.extJugar || d.abrir;
    if (emu && !(await aceptado(emu))) return;
    try {
      if (d.bajar) { ocupado(b, "Bajando…"); await invoke("consola_bajar", { id: d.bajar }); aviso("Listo para jugar"); }
      else if (d.jugar) { const rom = await elegir(d.ext); if (rom) { b.disabled = true; try { await invoke("consola_jugar", { rom, nucleo: d.jugar }); } finally { b.disabled = false; } } return; }
      else if (d.bios) { await invoke("consola_bios"); return; }
      else if (d.instalar) { ocupado(b, "Bajando de GitHub…"); const v = await invoke("emulador_instalar", { id: d.instalar }); aviso(`Instalado (${v})`); }
      else if (d.ubicar) {
        const c = await TAURI.dialog.open({ directory: true, title: "Carpeta del emulador" });
        if (!c) return;
        await invoke("emulador_ubicar", { id: d.ubicar, carpetaUsuario: c }); aviso("Listo");
      }
      else if (d.extJugar) { const j = await elegir(d.ext); if (j) await invoke("emulador_jugar", { id: d.extJugar, juego: j }); return; }
      else if (d.abrir) { await invoke("emulador_jugar", { id: d.abrir, juego: null }); return; }
    } catch (err) { aviso(String(err), "#f55"); }
    pintar();
  });
  // Se vuelve a pintar cada vez que se abre la página (estado al día).
  const pag = document.getElementById("pag-emuladores");
  new MutationObserver(() => { if (pag.classList.contains("visible")) pintar(); }).observe(pag, { attributes: true, attributeFilter: ["class"] });
  addEventListener("DOMContentLoaded", pintar); // espera a app.js (invoke, esc)
})();
