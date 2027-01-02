// REX · Copyright (C) 2026 CAZU · Licencia GPL-3.0-or-later (ver LICENSE).
// Tarjeta «Ray tracing» en la ficha de cada juego de DirectX 9 u 11 (pestaña Rendimiento).
(function () {
  "use strict";
  const T = window.__TAURI__;
  if (!T) return;
  const inv = (c, a) => T.core.invoke(c, a);
  const tr = s => window.RexIdioma?.t?.(s) ?? s;
  const con = (s, o) => tr(s).replace(/\{(\w)\}/g, (_, k) => o[k]);
  const esc = s => String(s).replace(/[&<>"]/g, c => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" }[c]));
  const p = (s, color) => `<p class="ayuda" style="margin:6px 0${color ? ";color:var(--" + color + ")" : ""}">${esc(s)}</p>`;
  const NIVELES = ["Apagado", "Suave", "Fuerte", "Máximo", "Máximo con sol"];

  let j = null, v = null, error = "", turno = 0;
  const caja = () => document.getElementById("detRayos");

  function estado() {
    if (v.error) return p(tr("En este juego no se pudo:") + " " + v.error, "warn");
    if (v.jugado === null) return p(tr("Listo. Abre el juego y entra a una parte en 3D. Si al volver sigue este mensaje, el juego no usa DirectX 9 ni 11 y no se puede."));
    if (!v.jugado && v.antialias) return p(tr("Este juego tiene encendido el antialias. Apágalo en sus opciones de gráficos, reinícialo y prueba otra vez."), "warn");
    if (!v.jugado) return p(tr("El juego abrió, pero REX no encontró una escena en 3D. Si jugaste un buen rato, con este juego no funciona."), "warn");
    return p(tr("Funcionando en este juego.") + (v.encima ? " " + tr("Aquí la luz también toca un poco los marcadores, porque el juego los dibuja junto con la escena.") : ""));
  }

  function html() {
    let c = `<b>💡 ${esc(tr("Ray tracing"))}</b>`;
    if (error) c += p(error, "bad");
    if (!v) return c;
    if (v.no) return c + p(v.no === "otra" ? tr("Este juego ya tiene otro programa que cambia su imagen (como ReShade o DXVK). REX no lo reemplaza.") : con("Este juego usa anti-trampas ({n}): REX no le pone nada para no arriesgar tu cuenta.", { n: v.no.replace("trampas:", "") }));
    return c + p(tr("REX lanza rayos sobre la escena: sombras suaves, luz que rebota y reflejos en el piso. Solo alcanza a lo que se ve en pantalla y pide bastante gráfica: si va lento, baja el nivel.") + " " + tr("«Máximo con sol» agrega sombras de mediodía: pruébalo en juegos viejos o sencillos, que casi no traen sombras."))
      + `<div class="botones"><select class="entrada" style="width:auto" aria-label="${esc(tr("Ray tracing"))}">${NIVELES.map((n, i) => `<option value="${i}"${i === v.nivel ? " selected" : ""}>${esc(tr(n))}</option>`).join("")}</select></div>`
      + (v.nivel ? estado() : "");
  }

  function dibujar() {
    const c = caja(); if (!c) return;
    c.hidden = !v && !error;
    if (c.hidden) return;
    c.innerHTML = html();
    const s = c.querySelector("select"); if (s) s.onchange = () => cambiar(+s.value, s);
  }

  async function cargar() {
    const yo = ++turno, de = j;
    try {
      const n = await inv("rayos_ver", { carpeta: de.carpeta });
      if (yo !== turno || j !== de) return;
      v = n;
    } catch (e) { if (yo !== turno) return; error = String(e); }
    dibujar();
  }

  async function cambiar(nivel, s) {
    const de = j; error = ""; s.disabled = true;
    try {
      // Pone una .dll en el juego: se avisa antes.
      if (v.nivel || !nivel || await window.RexDialogo.preguntar({ titulo: tr("¿Activar en este juego?"), texto: con("REX pone un archivo ({d}) en la carpeta del juego para dibujar la luz, y se quita al elegir «Apagado». Úsalo solo en juegos de un jugador.", { d: v.dll }), si: tr("Activar"), no: tr("Cancelar") }))
        await inv("rayos_poner", { carpeta: de.carpeta, nivel });
    } catch (e) { error = String(e); }
    if (j === de) await cargar();
  }

  function pintar(juego) {
    const c = caja(); if (!c) return;
    if (j?.carpeta !== juego.carpeta) { v = null; error = ""; c.hidden = true; }
    j = juego;
    cargar();
  }

  T.event.listen("juego-cerrado", () => { if (j) cargar(); });
  const antes = window.abrirDetalle;
  window.abrirDetalle = id => { antes(id); const juego = JUEGOS.find(x => x.id === id); if (juego) pintar(juego); };
})();
