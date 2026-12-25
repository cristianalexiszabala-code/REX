// REX móvil · puntaje del teléfono según sus componentes y qué consolas aguanta (cálculo en celular.rs).
// Solo avisa: nunca bloquea un juego. Firmado: CAZU
"use strict";
(() => {
  const R = window.REX;
  if (!R?.TAURI) return;
  const { $, esc, hoja, aviso } = R;
  const LS = "rex.celular";
  const NIVEL = [["Muy difícil", "no"], ["Algunos juegos", "algo"], ["La mayoría", "bien"], ["De sobra", "sobra"]];
  const PIEZA = { procesador: "Procesador", grafica: "Gráfica", ram: "RAM" };
  const FALTA = { procesador: "Le falta procesador", grafica: "Le falta gráfica", ram: "Le falta RAM", "64bits": "Necesita un equipo de 64 bits" };
  let datos = null, midiendo = null;
  try { datos = JSON.parse(localStorage.getItem(LS)); } catch {}

  const anillo = p => `<span class="anillo"><svg viewBox="0 0 36 36" aria-hidden="true"><circle cx="18" cy="18" r="15.9"/><circle cx="18" cy="18" r="15.9" pathLength="100" stroke-dasharray="${+p} 100"/></svg><b data-fijo>${+p}</b></span>`;

  function pintar() {
    const t = $("#tarjetaCelular");
    t.hidden = !datos;
    if (!datos) return;
    t.innerHTML = `<div class="cel-cab">${anillo(datos.puntaje)}<div><small>Tu celular</small><h2 data-fijo>${esc(datos.modelo)}</h2><p class="ayuda">${esc(datos.gama)}</p></div></div>
      <button class="b" type="button">Ver detalles</button>`;
    t.querySelector("button").onclick = abrir;
  }

  function medir() {
    return midiendo = midiendo || R.TAURI.core.invoke("celular_evaluar", { renderer: R.nombreGpu() })
      .then(d => { datos = d; localStorage.setItem(LS, JSON.stringify(d)); pintar(); dispatchEvent(new CustomEvent("rex-celular", { detail: d })); return d; },
        e => { datos = null; localStorage.removeItem(LS); pintar(); throw e; })
      .finally(() => { midiendo = null; });
  }
  const pedir = () => datos ? Promise.resolve(datos) : medir();

  const pieza = (p, limita) => `<div class="cel-pieza${p.id === limita ? " frena" : ""}">
    <b>${PIEZA[p.id] || esc(p.id)}</b><b data-fijo>${+p.puntos}</b>
    <i style="--p:${p.puntos / 100}"></i>
    <span data-fijo>${esc(p.detalle)}</span>${p.id === limita ? "<em>Es lo que más lo frena</em>" : ""}</div>`;
  const consola = c => `<div class="cel-consola"><b>${esc(c.nombre)}</b><span class="cel-nivel ${NIVEL[c.nivel][1]}">${NIVEL[c.nivel][0]}</span>
    ${c.fifa ? `<span>${esc(c.fifa)}</span>` : ""}${c.medida ? `<span class="cel-medida"><span>Velocidad en tus juegos</span> <b data-fijo>${+c.medida[0]} %</b></span>` : ""}${c.nivel < 2 && FALTA[c.falta] ? `<span>${FALTA[c.falta]}</span>` : ""}</div>`;

  async function abrir() {
    let d;
    try { d = await pedir(); } catch (e) { return aviso(String(e), true); }
    const pesadoNo = d.consolas.some(c => (c.id === "ps2" || c.id === "ps3") && c.nivel === 0);
    hoja(`<div class="cel-cab">${anillo(d.puntaje)}<div><h2>${esc(d.gama)}</h2><p class="ayuda" data-fijo>${esc([d.modelo, d.chip, d.android && "Android " + d.android].filter(Boolean).join(" · "))}</p></div></div>
      ${d.piezas.map(p => pieza(p, d.limita)).join("")}
      ${d.aproximado ? `<p class="ayuda">No reconocí tu gráfica: el puntaje es aproximado.</p>` : ""}
      <h3>Qué consolas aguanta</h3>
      ${d.consolas.map(consola).join("")}
      ${pesadoNo && R.hayPC() ? `<p class="ayuda">Lo pesado también lo puedes jugar desde tu PC.</p>` : ""}
      <p class="ayuda">Es un cálculo aproximado: cuenta el juego y cuánto se calienta el celular. REX no trae juegos ni BIOS de consolas.</p>
      <button class="b ancho" data-a="medir">Volver a medir</button>`,
      a => { if (a === "medir") medir().then(abrir, e => aviso(String(e), true)); });
    [...document.querySelectorAll("dialog.hoja > .tarjeta")].pop().scrollTop = 0; // el foco cae en el botón de abajo
  }

  window.REX_CELULAR = { datos: pedir, abrir };
  // Al volver de un juego puede haber una velocidad nueva.
  document.addEventListener("visibilitychange", () => { if (!document.hidden && datos) medir().catch(() => {}); });
  pintar();
  setTimeout(() => medir().catch(() => {}), 1500); // sin frenar el inicio
})();
