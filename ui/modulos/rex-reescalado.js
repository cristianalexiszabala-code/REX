// REX · Copyright (C) 2026 CAZU · Licencia GPL-3.0-or-later (ver LICENSE).
// v0.39: herramientas de reescalado. Dice cuáles tienes, instala las que se pueden, abre la
// página oficial de las demás y deja señalar una copia portátil que ya tengas.
// RexReescalado.pintar(caja, gpus) · RexReescalado.elegir(id, juego) → true si se puede usar.
(function () {
  const T = window.__TAURI__;
  const invoke = (c, a) => T ? T.core.invoke(c, a) : Promise.reject("Modo demostración");
  const esc = s => String(s).replace(/[&<>"]/g, c => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" }[c]));
  const avisar = (t, mal) => window.aviso?.(t, mal ? "var(--bad)" : undefined);
  const TIPO = { libre: ["Libre", "var(--ok,#7c7)"], gratis: ["Gratis", "var(--ok,#7c7)"], pago: ["De pago", "var(--warn,#fc6)"] };
  let ultimo = null; // [caja, gpus] de la última vez, para repintar

  const botones = h => h.por_juego
    ? `<button class="boton sec mini2" data-h="pagina">Página oficial</button>`
    : h.instalada ? (h.id === "gamescope" ? "" : `<button class="boton sec mini2" data-h="abrir">Abrir</button>`)
    : `${h.instalable ? `<button class="boton mini2" data-h="instalar">Instalar</button>` : ""}
       <button class="boton ${h.instalable ? "sec" : ""} mini2" data-h="pagina">Descargar de su página</button>
       ${h.ubicable ? `<button class="boton sec mini2" data-h="ubicar">Ya lo tengo</button>` : ""}`;

  const tarjeta = h => {
    const [n, color] = TIPO[h.tipo];
    const estado = h.por_juego ? "Se instala por juego, desde su ficha en la Biblioteca" : h.instalada ? "✓ Instalado" : "No está instalado";
    return `<div class="opt-tec" data-id="${h.id}"><b>${esc(h.nombre)}</b> <span style="font-size:11px;color:${color}">${n} · ${esc(h.licencia)}</span>
      <small>${esc(h.que_hace)}</small><small class="como" title="${esc(h.instalada || "")}">${estado}</small>
      <div class="botones" style="flex-wrap:wrap;gap:6px;margin-top:8px">${botones(h)}</div></div>`;
  };

  // Hace la acción; devuelve true si después la herramienta queda instalada.
  async function hacer(que, h, boton) {
    const texto = boton?.textContent;
    try {
      if (que === "pagina") { await invoke("reescalado_pagina", { id: h.id }); return false; }
      if (que === "abrir") { await invoke("herramienta_abrir", { cual: h.id }); return true; }
      if (que === "instalar") {
        if (boton) { boton.disabled = true; boton.textContent = "Instalando…"; }
        avisar("✓ " + await invoke("reescalado_instalar", { id: h.id })); return true;
      }
      const ruta = await T.dialog.open({ title: `Elige el programa ${h.nombre}`, filters: [{ name: h.nombre, extensions: ["exe"] }] });
      if (!ruta) return false;
      await invoke("reescalado_ubicar", { id: h.id, ruta }); avisar(`✓ ${h.nombre} listo`); return true;
    } catch (e) { avisar(String(e), true); return false; }
    finally { if (boton) { boton.disabled = false; boton.textContent = texto; } }
  }

  async function pintar(caja, gpus) {
    if (!caja) return;
    ultimo = [caja, gpus];
    let v;
    try { v = await invoke("reescalado_herramientas"); } catch (e) { caja.innerHTML = ""; return; }
    // Las de AMD y NVIDIA solo salen si tienes esa gráfica (o si no se pudo saber).
    const marcas = (gpus || []).map(g => g.fabricante);
    v = v.filter(h => !h.gpu || !marcas.length || marcas.includes(h.gpu));
    caja.innerHTML = v.map(tarjeta).join("");
    caja.querySelectorAll("[data-h]").forEach(b => b.onclick = async () => {
      const h = v.find(x => x.id === b.closest("[data-id]").dataset.id);
      if (await hacer(b.dataset.h, h, b) && b.dataset.h !== "abrir") pintar(caja, gpus);
    });
  }

  // Al marcar Magpie o Lossless Scaling en un juego: avisa de anti-trampas y, si falta, ofrece conseguirlo.
  async function elegir(id, juego) {
    if (id !== "magpie" && id !== "lossless") return true;
    const h = (await invoke("reescalado_herramientas").catch(() => [])).find(x => x.id === id);
    if (!h) { avisar("Esa herramienta solo existe en Windows", true); return false; }
    const ac = await invoke("seguridad_antitrampas", { carpeta: juego.carpeta || null }).catch(() => []);
    if (ac.length && !await window.RexPreguntar("Este juego tiene anti-trampas",
      `<p>Encontré: <b>${ac.map(esc).join(", ")}</b>.</p><p>${esc(h.nombre)} no toca el juego, solo agranda su ventana, y sus autores no lo consideran trampa. Aun así, nadie puede garantizar que un anti-trampas no se queje. Tú decides.</p>`,
      "Entiendo, usarlo", "Cancelar")) return false;
    if (h.instalada) return true;
    if (h.instalable) {
      if (!await window.RexPreguntar(`Falta ${h.nombre}`, `<p>Es gratis y de código abierto (${esc(h.licencia)}). REX lo instala con winget, el instalador de Windows, que comprueba que el archivo sea el del autor.</p><p>Si ya lo tienes en otra carpeta, cancela y señálalo en Monitor › Reescalado con «Ya lo tengo».</p>`, "Instalar", "Cancelar")) return false;
      avisar(`Instalando ${h.nombre}…`);
      const bien = await hacer("instalar", h); if (bien && ultimo) pintar(...ultimo);
      return bien;
    }
    if (await window.RexPreguntar(`Falta ${h.nombre}`, `<p>Es ${h.tipo === "pago" ? "de pago; REX solo te lleva a su página oficial" : "gratis"}. Cuando lo tengas, vuelve a marcarlo aquí.</p>`, "Ver su página", "Cancelar")) await hacer("pagina", h);
    return false;
  }

  T?.event.listen("reescalado-aviso", e => { const { bien, texto } = e.payload; avisar(`Magpie: ${texto}`, !bien); });
  window.RexReescalado = { pintar, elegir };
})();
