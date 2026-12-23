// REX · Copyright (C) 2026 CAZU · Licencia GPL-3.0-or-later (ver LICENSE).
// Emuladores › «Juegos de Android» (v0.39): abrir .apk/.apks/.xapk con LDPlayer, MuMu o
// BlueStacks, y jugar lo instalado en el celular por cable (scrcpy). Rust: apk_pc.rs.
"use strict";
(() => {
  const caja = document.getElementById("apkLista");
  if (!caja) return;
  const mb = b => (b > 1e9 ? (b / 1e9).toFixed(1) + " GB" : Math.max(1, Math.round(b / 1e6)) + " MB");
  let E = null, ocupado = false;
  const fila = 'style="display:flex;gap:8px;flex-wrap:wrap;align-items:center;margin-top:10px"';

  async function pintar() {
    if (ocupado) return;
    try { E = await invoke("apk_pc_estado"); } catch (e) { caja.innerHTML = `<div class="tarjeta"><p class="ayuda">${esc(e)}</p></div>`; return; }
    const listos = E.emuladores.filter(e => e.instalado);
    let emu = localStorage.getItem("rex-apk-emu");
    if (!listos.some(e => e.id === emu)) emu = listos[0]?.id;
    const juegos = E.juegos.map(j => `<div ${fila}><span style="flex:1;min-width:180px"><b>${esc(j.nombre)}</b> <small>${mb(j.bytes)}${j.solo_arm ? " · hecho solo para celular: puede ir más lento" : ""}</small></span>
      ${emu ? `<button class="boton" data-jugar="${esc(j.paquete)}">Jugar</button>` : ""}<button class="boton sec" data-quitar="${esc(j.paquete)}">Quitar</button></div>`).join("");
    const elegir = listos.length > 1 ? `<label class="ayuda">Abrir con <select id="apkEmu" style="background:#1d1530;color:#fff;padding:6px;border-radius:8px">${listos.map(e => `<option value="${e.id}"${e.id === emu ? " selected" : ""}>${esc(e.nombre)}</option>`).join("")}</select></label>` : emu ? `<small>Se abren con ${esc(listos[0].nombre)}</small>` : "";
    const falta = emu ? "" : E.windows ? `<p class="ayuda">Para jugarlos en el PC necesitas un emulador de Android. Son gratis pero de otras empresas: no son de código libre y traen publicidad, así que al instalarlos rechaza los programas extra. Recomendado: LDPlayer. Piden unos 10 GB libres, 8 GB de RAM y la virtualización (VT) encendida en la BIOS.</p>
      <div ${fila}>${E.emuladores.map(e => `<button class="boton sec" data-web="${e.id}">Página de ${esc(e.nombre)}</button><button class="boton sec" data-ubicar="${e.id}">Ya lo tengo…</button>`).join("")}</div>`
      : `<p class="ayuda">En Linux y Mac, REX todavía no abre emuladores de Android. Puedes jugar por cable.</p>`;
    caja.innerHTML = `<div class="tarjeta" style="margin-bottom:16px"><h2>Juegos de Android</h2>
      <p class="ayuda">Agrega un .apk, .apks o .xapk tuyo, o mándalo desde la app REX del celular. Algunos juegos no abren en emuladores porque revisan la compra en Google Play o traen anti-trampas: esos juégalos por cable.</p>
      ${falta}${juegos}
      <div ${fila}><button class="boton ${emu && juegos ? "sec" : ""}" data-agregar>Agregar juego…</button>${elegir}</div>
      <hr style="opacity:.2;margin:16px 0"><b>Jugar los del celular por cable</b>
      <p class="ayuda">Ves y manejas tu celular en una ventana del PC, con todos sus juegos. Usa scrcpy (libre, sin anuncios) y un cable USB.</p>
      <button class="boton sec" data-cable>${E.scrcpy ? "Abrir mi celular" : "Instalar scrcpy y abrir"}</button>
      <p class="ayuda" id="apkMsg" role="status"></p></div>`;
  }
  const decir = t => { const m = document.getElementById("apkMsg"); if (m) m.textContent = t; };

  caja.addEventListener("change", ev => { if (ev.target.id === "apkEmu") localStorage.setItem("rex-apk-emu", ev.target.value); });
  caja.addEventListener("click", async ev => {
    const b = ev.target.closest("button");
    if (!b || ocupado) return;
    const d = b.dataset;
    let fin = "";
    ocupado = true; b.disabled = true;
    try {
      if (d.web) await invoke("apk_pc_web", { emulador: d.web });
      else if (d.ubicar) {
        const c = await TAURI.dialog.open({ directory: true, title: "Carpeta del emulador" });
        if (c) await invoke("apk_pc_ubicar", { emulador: d.ubicar, carpetaUsuario: c });
      } else if ("agregar" in d) {
        const r = await TAURI.dialog.open({ title: "Elige el juego de Android", filters: [{ name: "Juegos de Android", extensions: ["apk", "apks", "xapk"] }] });
        if (r) { decir("Copiando el juego…"); const j = await invoke("apk_pc_agregar", { ruta: r }); aviso(`«${j.nombre}» listo`); }
      } else if (d.quitar) {
        const j = E.juegos.find(x => x.paquete === d.quitar);
        if (await window.RexPreguntar("Quitar juego", `<p>REX borra su copia de «${esc(j.nombre)}». Lo instalado en el emulador y sus partidas se quedan.</p>`, "Quitar", "Cancelar")) await invoke("apk_pc_quitar", { paquete: d.quitar });
      } else if (d.jugar) {
        const emulador = document.getElementById("apkEmu")?.value || E.emuladores.find(e => e.instalado).id;
        await invoke("apk_pc_jugar", { emulador, paquete: d.jugar });
      } else if ("cable" in d) {
        if (!E.scrcpy) { decir("Bajando scrcpy de su GitHub…"); await invoke("emulador_instalar", { id: "scrcpy" }); }
        decir("Buscando tu celular…");
        await invoke("apk_pc_cable");
      }
    } catch (e) { fin = String(e); aviso(fin, "#f55"); }
    ocupado = false;
    await pintar();
    decir(fin);
  });
  const pag = document.getElementById("pag-emuladores");
  const visible = () => pag.classList.contains("visible");
  new MutationObserver(() => { if (visible()) pintar(); }).observe(pag, { attributes: true, attributeFilter: ["class"] });
  addEventListener("DOMContentLoaded", () => {
    if (visible()) pintar();
    TAURI.event?.listen("apk-pc", e => decir(e.payload));
    // El celular mandó un juego de Android (intercambio_pc.rs): entra solo a esta lista.
    TAURI.event?.listen("puente-llego-apk", async e => {
      try { const j = await invoke("apk_pc_agregar", { ruta: e.payload.ruta }); aviso(`«${j.nombre}» llegó del celular: está en Emuladores`); }
      catch (err) { aviso(String(err), "#f55"); }
      if (visible()) pintar();
    });
  });
})();
