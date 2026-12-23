// REX · Copyright (C) 2026 CAZU · Licencia GPL-3.0-or-later (ver LICENSE).
// v0.39: «Puntaje de tu PC» en Monitor: puntaje del equipo, FPS aproximados de tus juegos,
// «¿Me corre este juego?» y juegos recomendados. Cálculo en src-tauri/src/rendimiento/.
"use strict";
(() => {
  const pag = document.getElementById("pag-monitor");
  if (!pag || typeof invoke !== "function") return;
  const e = s => (typeof esc === "function" ? esc(s) : String(s ?? ""));
  const COLOR = { sobrado: "var(--ok, #4ade80)", bien: "var(--ok, #4ade80)", justo: "var(--warn, #fbbf24)", no: "var(--bad, #f55)" };
  const TEXTO = { sobrado: "Va sobrado", bien: "Va bien", justo: "Va justo", no: "No le alcanza" };

  const t = document.createElement("div");
  t.className = "tarjeta"; t.style.marginTop = "18px";
  t.innerHTML = `<h2>🏆 Puntaje de tu PC</h2>
    <div id="rendPc"><p class="ayuda">Midiendo tu equipo…</p></div>
    <div class="botones" style="margin-top:12px;flex-wrap:wrap;gap:8px">
      <button class="boton" id="rendJuegos">🎮 ¿Cómo corren mis juegos?</button>
      <button class="boton sec" id="rendSugerir">⭐ Recomiéndame juegos</button>
      <button class="boton sec" id="rendMedir">🔄 Medir otra vez</button>
    </div>
    <div style="display:flex;gap:8px;margin-top:12px">
      <input class="entrada" id="rendBuscar" placeholder="¿Me corre…? Escribe un juego de Steam" style="flex:1">
      <button class="boton sec" id="rendBuscarBtn">Buscar</button>
    </div>
    <div id="rendLista" style="margin-top:10px"></div>
    <p class="ayuda" style="margin-top:10px">Los FPS son aproximados (pueden variar ±25 %): salen de los requisitos que el juego publica en Steam comparados con tu equipo, a la resolución de tu pantalla. REX no cambia nada al medir.</p>`;
  const opt = document.getElementById("optLista")?.closest(".tarjeta");
  opt ? pag.insertBefore(t, opt) : pag.append(t);
  const $r = s => t.querySelector(s);
  const lista = $r("#rendLista");

  async function medir(otra) {
    const caja = $r("#rendPc");
    caja.innerHTML = `<p class="ayuda">Midiendo tu equipo…</p>`;
    try {
      const p = await invoke("rendimiento_pc", { otraVez: !!otra });
      const q = p.equipo;
      caja.innerHTML = `<div style="display:flex;gap:18px;align-items:center;flex-wrap:wrap">
          <div style="font-size:2.6em;font-weight:800;line-height:1">${p.puntaje}</div>
          <div style="flex:1;min-width:220px"><b>${e(p.gama)}</b><br><small class="ayuda">Referencia: 100 = GTX 1050 Ti + Core i5-8400 + 16 GB</small></div></div>
        <div class="ayuda" style="margin-top:10px;line-height:1.7">
          🎨 Gráfica: <b>${e(p.gpu_nombre)}</b> · ${q.gpu} pts${q.vram_gb ? ` · ${q.vram_gb.toFixed(0)} GB` : ""}${p.gpu_reconocida ? "" : " <i>(no la reconozco: puntaje supuesto)</i>"}<br>
          🧠 Procesador: <b>${e(p.cpu_nombre || "desconocido")}</b> · ${q.cpu} pts · ${p.hilos} hilos<br>
          💾 RAM: <b>${q.ram_gb.toFixed(0)} GB</b>${p.ssd == null ? "" : p.ssd ? " · disco SSD" : " · disco HDD (cargas lentas)"}<br>
          🖥️ Pantalla: <b>${q.ancho}×${q.alto} a ${q.hz} Hz</b>${p.portatil ? " · portátil (enchúfalo para jugar)" : ""}</div>`;
    } catch (x) { caja.innerHTML = `<p class="ayuda">No pude medir el equipo: ${e(x)}</p>`; }
  }

  const fps = est => est.fps_bajo === est.fps_alto ? `≈ ${est.fps_alto} FPS` : `≈ ${est.fps_alto} FPS en alto · ${est.fps_bajo} en bajo`;
  function pintar(filas, vacio) {
    if (!filas.length) { lista.innerHTML = `<p class="ayuda">${vacio}</p>`; return; }
    lista.innerHTML = filas.map(f => {
      const est = f.estimacion;
      const req = [f.minimos && `Mínimo: ${f.minimos.gpu_texto || f.minimos.cpu_texto}`, f.recomendados && `Recomendado: ${f.recomendados.gpu_texto || f.recomendados.cpu_texto}`].filter(Boolean).join(" · ");
      return `<div style="display:flex;gap:10px;align-items:flex-start;padding:8px 0;border-top:1px solid var(--line, rgba(255,255,255,.08))">
        <span style="width:10px;height:10px;border-radius:50%;margin-top:6px;flex:none;background:${est ? COLOR[est.nivel] : "#888"}"></span>
        <div style="flex:1"><b>${e(f.nombre)}</b> ${est ? `· <span style="color:${COLOR[est.nivel]}">${TEXTO[est.nivel]}</span> · ${fps(est)}${est.calidad !== "—" ? ` · calidad sugerida: <b>${est.calidad}</b>` : ""}` : `· <small class="ayuda">sin datos de requisitos</small>`}
        ${est && est.avisos.length ? `<br><small>${est.avisos.map(e).join(" ")}</small>` : ""}
        ${req ? `<br><small class="ayuda">${e(req)}</small>` : ""}</div></div>`;
    }).join("");
  }

  async function correr(boton, cmd, args, vacio, filtro) {
    if (t.querySelector("[data-calc]")) return; // una consulta a la vez: comparten la lista
    const txt = boton.textContent;
    boton.disabled = true; boton.dataset.calc = ""; boton.textContent = "Calculando…";
    lista.innerHTML = `<p class="ayuda">Leyendo requisitos de Steam (la primera vez tarda un poco; luego los recuerdo 30 días)…</p>`;
    try { let f = await invoke(cmd, args); if (filtro) f = f.filter(filtro); pintar(f, vacio); }
    catch (x) { lista.innerHTML = `<p class="ayuda">${e(x)}</p>`; }
    boton.disabled = false; delete boton.dataset.calc; boton.textContent = txt;
  }

  $r("#rendMedir").onclick = () => medir(true);
  $r("#rendJuegos").onclick = ev => correr(ev.currentTarget, "rendimiento_biblioteca", {}, "Tu biblioteca está vacía. Agrega juegos y vuelve aquí.");
  $r("#rendSugerir").onclick = ev => correr(ev.currentTarget, "rendimiento_sugerencias", {}, "No pude leer Steam ahora (¿hay internet?).", f => f.estimacion.nivel !== "no");
  const buscar = () => correr($r("#rendBuscarBtn"), "rendimiento_buscar", { nombre: $r("#rendBuscar").value }, "No encontré ese juego.");
  $r("#rendBuscarBtn").onclick = buscar;
  $r("#rendBuscar").onkeydown = ev => { if (ev.key === "Enter") buscar(); };

  TAURI?.event?.listen("rendimiento-avance", ev => {
    const b = t.querySelector("[data-calc]"); if (b && ev.payload.total) b.textContent = `Calculando ${ev.payload.van + 1} de ${ev.payload.total}…`;
  });

  // Mide solo cuando la tarjeta se ve (no gasta nada al abrir REX).
  let medido = false;
  new IntersectionObserver(es => { if (!medido && es.some(x => x.isIntersecting)) { medido = true; medir(false); } }).observe(t);
  if (typeof COMANDOS !== "undefined") COMANDOS.push(["Puntaje de mi PC y FPS de mis juegos", () => { document.querySelector('[data-pag="monitor"]')?.click(); setTimeout(() => t.scrollIntoView({ behavior: "smooth" }), 200); }]);
})();
