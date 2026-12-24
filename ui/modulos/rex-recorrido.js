// REX · Copyright (C) 2026 CAZU · Licencia GPL-3.0-or-later (ver LICENSE).
// Tutorial corto (v0.40): enseña lo mejor de REX señalando cada sección del menú. Sale solo al crear un perfil, después de las
// preguntas, y se repite en Ajustes. La guía larga para conectar PC y celular sigue en rex-tutorial.js: aquí solo se enlaza.
(function (root) {
  "use strict";
  const esc = s => String(s).replace(/[&<>"]/g, c => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" }[c]));
  // pag = sección del menú que se señala y se abre detrás; boton = [texto, qué hace] (cierra el tutorial y te lleva)
  const PASOS = [
    { pag: "biblioteca", icono: "🎮", t: "Empieza por tus juegos", d: "Agrega la carpeta de un juego y REX te dice con qué está hecho y qué puedes hacer con él. Cada juego tiene su propia página." },
    { pag: "biblioteca", icono: "🌎", t: "Traduce tus juegos", d: "Abre un juego y entra en Traducir. Funciona en tu PC sin internet o en la nube, y ves cada frase mientras se traduce. Los archivos originales quedan guardados." },
    { pag: "biblioteca", icono: "⚡", t: "Trucos y partidas", d: "En la página de cada juego puedes cambiar dinero, objetos o niveles de tus partidas. REX siempre hace una copia antes." },
    { pag: "biblioteca", icono: "🧩", t: "Mods y herramientas", d: "En la página de cada juego puedes poner mods, apagarlos y volver al original. En Herramientas ves por qué un juego no abre." },
    { pag: "celular", icono: "📱", t: "Tus juegos en el celular", d: "Copia un juego del PC al celular o del celular al PC, o juega en el celular lo que corre en tu PC.", boton: ["Conectar mi celular", () => root.RexTutorial?.abrir({ desde: "pc" })] },
    { pag: "celular", icono: "💾", t: "Tus partidas van contigo", d: "Las partidas pasan del PC al celular y del celular al PC, y sigues donde ibas. En la app del celular, toca el juego y elige «Partidas con el PC»." },
    { pag: "emuladores", icono: "🤖", t: "Android y consolas en tu PC", d: "Abre juegos de Android en el PC, o los que ya tienes en tu celular. Aquí también están los emuladores de consolas.", boton: ["Ver juegos de Android", () => root.ir("emuladores")] },
    { pag: "monitor", icono: "🚀", t: "Que tu PC rinda más", d: "Mira cuánto usa tu PC y déjalo listo para jugar con un botón. Todo se puede deshacer." },
    { pag: "sala", icono: "🎲", t: "¿No sabes qué jugar?", d: "La Sala elige por ti con una ruleta y tiene retos, un torneo de portadas y un diario de lo que juegas." },
    { pag: "casita", icono: "🏠", t: "Tu mascota tiene casa", d: "Juega, traduce y cumple misiones para ganar cajas con mascotas, muebles y gorros.", boton: ["Ver mis cajas", () => root.RexCasita?.ir("cajas")] },
  ];
  const CSS = `
.rxr{position:fixed;inset:0;z-index:70}
.rxr-luz{position:absolute;border-radius:14px;box-shadow:0 0 0 3px var(--accent),0 0 0 9999px rgba(6,3,14,.66);transition:left .3s,top .3s,width .3s,height .3s;pointer-events:none}
.rxr-luz.sin{box-shadow:0 0 0 9999px rgba(6,3,14,.66)}
.rxr-carta{position:absolute;width:min(560px,calc(100vw - 32px));max-height:calc(100vh - 32px);overflow:auto;padding:32px;border-radius:var(--radius,18px);background:var(--panel-solid,#1b1029);color:var(--text);border:1px solid var(--line);box-shadow:0 24px 60px rgba(0,0,0,.5);transition:top .3s,left .3s}
.rxr-cab{display:flex;gap:22px;align-items:center}.rxr-cab h2{margin:4px 0 0;font-size:27px;line-height:1.2}.rxr-cab small{font-size:15px;color:var(--muted)}
.rxr-dib{flex:none;width:116px;height:116px;display:grid;place-items:center;position:relative;border-radius:16px;background:color-mix(in srgb,var(--accent) 18%,transparent)}
.rxr-dib b{position:absolute;right:-6px;bottom:-6px;font-size:34px}
.rxr-carta p{margin:22px 0 0;font-size:18px;line-height:1.6}
.rxr-carta .boton{min-height:48px;padding:10px 22px;font-size:16px}
.rxr-ver{margin-top:20px}
.rxr-puntos{display:flex;gap:5px;margin:26px 0}.rxr-puntos i{flex:1;height:5px;border-radius:4px;background:color-mix(in srgb,var(--text) 16%,transparent)}.rxr-puntos .on{background:var(--accent)}
.rxr-pie{display:flex;flex-wrap:wrap;gap:12px;align-items:center}.rxr-pie .fin{margin-left:auto}
.rxr-saltar{font:inherit;font-size:16px;color:var(--muted);background:none;border:0;padding:8px 4px;cursor:pointer}.rxr-saltar:hover{color:var(--text)}
.sin-anim .rxr :is(.rxr-luz,.rxr-carta){transition:none}@media (prefers-reduced-motion:reduce){.rxr-luz,.rxr-carta{transition:none}}`;

  function abrir() {
    if (document.querySelector(".rxr")) return;
    if (!document.getElementById("rxr-css")) { const s = document.createElement("style"); s.id = "rxr-css"; s.textContent = CSS; document.head.append(s); }
    document.querySelector(".rxa-cerrar")?.click(); // si se pidió desde el panel de Ajustes, taparía el menú
    const capa = document.createElement("div"), foco = document.activeElement; let n = 0; capa.className = "rxr";
    capa.innerHTML = `<div class="rxr-luz"></div><div class="rxr-carta" role="dialog" aria-modal="true" aria-labelledby="rxr-t"></div>`;
    const luz = capa.firstChild, carta = capa.lastChild;
    const cerrar = (fn = () => root.ir("inicio")) => { removeEventListener("keydown", tecla, true); removeEventListener("resize", ubicar); capa.remove(); foco?.isConnected && foco.focus?.({ preventScroll: true }); fn(); };
    function ubicar() {
      const b = document.querySelector(`.nav-item[data-pag="${PASOS[n].pag}"]`), r = b?.getBoundingClientRect(), hay = r && r.width > 0 && r.height > 0, W = innerWidth, H = innerHeight, w = carta.offsetWidth, h = carta.offsetHeight;
      luz.classList.toggle("sin", !hay);
      Object.assign(luz.style, hay ? { left: r.left - 3 + "px", top: r.top - 3 + "px", width: r.width + 6 + "px", height: r.height + 6 + "px" } : { left: W / 2 + "px", top: H / 2 + "px", width: 0, height: 0 });
      const alLado = hay && r.right + 24 + w < W;
      Object.assign(carta.style, { left: (alLado ? r.right + 24 : Math.max(16, (W - w) / 2)) + "px", top: Math.max(16, Math.min(H - h - 16, alLado ? r.top - 20 : (H - h) / 2)) + "px" });
    }
    function pintar() {
      const p = PASOS[n], ult = n === PASOS.length - 1; root.ir(p.pag);
      carta.innerHTML = `<div class="rxr-cab"><span class="rxr-dib" aria-hidden="true"><i></i><b>${p.icono}</b></span><div><small>${n + 1} / ${PASOS.length}</small><h2 id="rxr-t">${esc(p.t)}</h2></div></div><p>${esc(p.d)}</p>${p.boton ? `<button class="boton sec rxr-ver" data-a="ver">${esc(p.boton[0])} →</button>` : ""}
        <div class="rxr-puntos" aria-hidden="true">${PASOS.map((_, i) => `<i class="${i <= n ? "on" : ""}"></i>`).join("")}</div>
        <div class="rxr-pie">${ult ? "" : `<button class="rxr-saltar" data-a="x">Saltar tutorial</button>`}${n ? `<button class="boton sec" data-a="ant">Atrás</button>` : ""}<button class="boton fin" data-a="${ult ? "x" : "sig"}">${ult ? "Empezar a usar REX" : "Siguiente"}</button></div>`;
      try { const v = root.RexAjustes?.v || {}; carta.querySelector(".rxr-dib i").append(root.RexMascota.muestra(v["masc.personaje"] || "gato", v["masc.estilo"] || "hd", 102)); } catch (_) { /* sin mascota queda el icono */ }
      ubicar(); carta.querySelector(".fin").focus({ preventScroll: true });
    }
    const mover = d => { const q = n + d; if (q >= 0 && q < PASOS.length) { n = q; pintar(); } };
    const tecla = e => {
      if (e.key === "Escape") { e.preventDefault(); e.stopPropagation(); cerrar(); }
      else if (e.key === "ArrowRight" || e.key === "ArrowLeft") { e.preventDefault(); e.stopPropagation(); mover(e.key === "ArrowRight" ? 1 : -1); }
      else if (e.key === "Tab") { const l = [...carta.querySelectorAll("button")], i = l.indexOf(document.activeElement); e.preventDefault(); l[(i + (e.shiftKey ? -1 : 1) + l.length) % l.length].focus(); }
      else if (e.ctrlKey) e.stopPropagation(); // los atajos de REX esperan
    };
    carta.onclick = e => { const a = e.target.closest("button")?.dataset.a; if (a === "x") cerrar(); else if (a === "ver") cerrar(PASOS[n].boton[1]); else if (a) mover(a === "sig" ? 1 : -1); };
    addEventListener("keydown", tecla, true); addEventListener("resize", ubicar); document.body.append(capa); pintar();
    for (const t of [400, 1200, 2500]) setTimeout(() => capa.isConnected && ubicar(), t); // la bienvenida aún mueve el menú al salir
  }
  // Inicio: que se sepa que las partidas pasan entre PC y celular (se puede quitar con ✕).
  const ini = document.getElementById("iniPartidas");
  if (ini && !localStorage.getItem("rex-ini-partidas")) {
    ini.hidden = false;
    ini.querySelector("[data-a=ver]").onclick = () => root.ir("celular");
    ini.querySelector("[data-a=x]").onclick = () => { ini.hidden = true; localStorage.setItem("rex-ini-partidas", "1"); };
  }
  root.RexRecorrido = { abrir, PASOS };
  if (typeof COMANDOS !== "undefined") COMANDOS.push(["Tutorial de REX", abrir]);
})(window);
