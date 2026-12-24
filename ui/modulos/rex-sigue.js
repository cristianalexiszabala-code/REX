// REX · Copyright (C) 2026 CAZU · Licencia GPL-3.0-or-later (ver LICENSE).
// Un solo botón principal por juego que dice lo que sigue: en la ficha, en Inicio y en el héroe clásico.
// Jugar nunca desaparece: cuando toca otra cosa, queda al lado como secundario.
/* global JUEGOS, PERDIDAS, jugando, abierto, trCorriendo, trCarpeta, invoke, traducirJuego, reaplicarTraduccion, jugar */
(() => {
  "use strict";
  const $ = s => document.querySelector(s);
  // Los mismos que motores.rs `traduce()`.
  const TRADUCIBLE = /^(RPG Maker|AliceSoft|Ren'Py|TyranoScript|KiriKiri|Wolf RPG|Unity)/;
  const pct = () => parseInt($("#pct")?.textContent, 10) || 0;

  /* ---------- juegos con traducción puesta por REX (una sola consulta) ---------- */
  let anot = null, clave = null, pidiendo = null; // anot null = aún no se sabe
  function anotadas(forzar) {
    const carpetas = JUEGOS.map(j => j.carpeta), k = carpetas.join("|");
    if (!window.__TAURI__ || (!forzar && k === clave)) return pidiendo || Promise.resolve(anot);
    clave = k;
    const mia = pidiendo = invoke("traduccion_anotadas", { carpetas })
      .then(r => { if (pidiendo === mia) { anot = new Set(r); pintar(); } return anot; })
      .catch(e => { console.warn("sigue", e); clave = null; return anot; });
    return mia;
  }

  /** La primera regla que se cumpla. */
  function de(j) {
    const boton = (id, t, porque, f) => ({ id, t, porque, f });
    const aTraducir = () => traducirJuego(j.carpeta);
    if (jugando.has(j.id)) return boton("jugando", "● Jugando…", "", null);
    if (trCorriendo && trCarpeta === j.carpeta) return boton("viendo", `Ver la traducción (${pct()} %)`, "REX la está traduciendo.", aTraducir);
    if (PERDIDAS[j.carpeta]) return boton("reponer", "Volver a poner la traducción", "Una actualización del juego la quitó.", b => reaplicarTraduccion(j.carpeta, b));
    const n = window.RexGuia?.falta(j.carpeta) || 0;
    if (n >= 95) return boton("poner", "Poner la traducción", "Está lista y falta ponerla en el juego.", aTraducir);
    if (n) return boton("terminar", n > 1 ? `Terminar la traducción (${n} %)` : "Terminar la traducción", "La dejaste a medias.", aTraducir);
    const destino = $("#trDestino")?.value;
    if (!j.ultima_vez && TRADUCIBLE.test(j.motor || "") && anot && !anot.has(j.carpeta) && !(j.ficha?.espanol && destino === "es"))
      return boton("traducir", "Traducir", "Es nuevo y REX puede traducirlo.", aTraducir);
    return boton("jugar", "▶ Jugar", "", () => jugar(j.id));
  }
  const soloJugar = s => s.id === "jugar" || s.id === "jugando";

  /* Pone (o esconde) el botón que sigue delante de un botón Jugar que ya existe. */
  function junto(jugarBtn, idSigue, j) {
    let b = document.getElementById(idSigue);
    if (!b) { b = document.createElement("button"); b.id = idSigue; b.className = jugarBtn.classList.contains("grande") ? "boton grande" : "boton"; jugarBtn.before(b); }
    const s = j && de(j), otro = !!s && !soloJugar(s);
    b.hidden = !otro; jugarBtn.classList.toggle("sec", otro);
    if (otro) {
      if (b.dataset.t !== s.t) { b.dataset.t = s.t; b.textContent = s.t; b.disabled = false; } // RexIdioma lo traduce solo
      b.onclick = () => s.f(b);
    }
    return s;
  }
  function ficha() {
    const j = JUEGOS.find(x => x.id === abierto); if (!j) return;
    const s = junto($("#detJugar"), "detSigue", j), p = $("#detPorque");
    p.hidden = !s.porque;
    if (p.dataset.t !== s.porque) { p.dataset.t = s.porque; p.textContent = s.porque; }
  }
  // Héroe del Inicio clásico: el mismo juego que elige pintarInicio().
  function heroe() {
    const j = [...JUEGOS].sort((a, b) => (b.ultima_vez || b.agregado) - (a.ultima_vez || a.agregado))[0];
    if (j) junto($("#heroeJugar"), "heroeSigue", j);
  }
  function pintar() {
    ficha(); heroe();
    // En el Inicio nuevo solo se cambia el texto: repintarlo entero repetiría sus animaciones.
    const b = $('#rexInicio [data-a="sigue"]');
    if (b) { const j = JUEGOS.find(x => x.id === b.dataset.juego); if (j) { const t = window.RexIdioma?.t(de(j).t) || de(j).t; if (b.textContent !== t) b.textContent = t; } }
  }

  function evento(que) {
    if (que === "traduccion-aplicada" || que === "traduccion-quitada") anotadas(true);
    pintar();
  }

  const envolver = (nombre, despues) => { const f = window[nombre]; if (f) window[nombre] = (...a) => { const r = f(...a); despues(); return r; }; };
  envolver("abrirDetalle", ficha);
  envolver("pintarInicio", heroe);
  envolver("pintarBiblioteca", () => { if (JUEGOS.length) anotadas(); pintar(); });
  // Empieza o termina una traducción, o avanza el porcentaje.
  new MutationObserver(pintar).observe($("#btnIniciar"), { attributes: true, attributeFilter: ["disabled", "hidden"] });
  new MutationObserver(pintar).observe($("#pct"), { childList: true, characterData: true, subtree: true });

  /* ---------- «⋯ Más» de la ficha: se cierra al tocar fuera, al elegir o con Esc ---------- */
  const mas = $("#detMas");
  document.addEventListener("click", e => { if (mas.open && !e.target.closest("#detMas > summary")) mas.open = false; });
  document.addEventListener("keydown", e => { if (mas.open && e.key === "Escape") { e.preventDefault(); e.stopPropagation(); mas.open = false; mas.firstElementChild.focus(); } }, true);

  window.RexSigue = { de, pintar, anotadas, evento };
  if (JUEGOS.length) { anotadas(); pintar(); }
})();
