// REX · Copyright (C) 2026 CAZU · Licencia GPL-3.0-or-later (ver LICENSE).
// Decoración de Navidad: lucecitas, nieve, gorritos y colores. Sirve en el PC y en el celular (copia idéntica en
// android/movil y src-tauri/movil). No toca los fondos: va encima. Solo anima transform y opacity (gráficas integradas).
(function (root) {
  "use strict";
  const PC = !!document.querySelector(".lateral"), doc = document.documentElement;
  const COLORES = ["#ff4b4b", "#ffc94d", "#3ddc84", "#4aa8ff"];
  let v = {}, activa = false, enJuego = false, vigia = null;

  /* ---------- fecha ---------- */
  function hoy() {
    let s = ""; try { s = localStorage.getItem("rex.navidad.fecha") || ""; } catch (e) {}
    return /^\d{4}-\d\d-\d\d$/.test(s) ? new Date(s + "T12:00:00") : new Date();
  }
  const temporada = d => d.getMonth() === 11 || (d.getMonth() === 0 && d.getDate() <= 6);
  function saludo() {
    const d = hoy(), m = d.getMonth(), n = d.getDate();
    if ((m === 11 && n === 31) || (m === 0 && n === 1)) return "¡Feliz Año Nuevo!";
    return m === 11 && n <= 25 ? "¡Feliz Navidad!" : "¡Felices fiestas!";
  }

  /* ---------- dibujos (SVG en mosaico) ---------- */
  const url = (w, h, cuerpo, extra = "") => `url("data:image/svg+xml,${encodeURIComponent(`<svg xmlns="http://www.w3.org/2000/svg" width="${w}" height="${h}" viewBox="0 0 ${w} ${h}"${extra}>${cuerpo}</svg>`)}")`;
  const bombillo = (i, op) => `<ellipse cx="${20 + i * 40}" cy="18" rx="4.5" ry="6.5" fill="${COLORES[i]}" opacity="${op}"/>`;
  const casquillo = i => `<rect x="${17.5 + i * 40}" y="8.5" width="5" height="4" rx="1" fill="#2f4a37"/>`;
  const APAGADAS = url(160, 34, `<path d="M0 4Q40 18 80 4Q120 18 160 4" fill="none" stroke="#1f5c34" stroke-width="2"/>` + [0, 1, 2, 3].map(i => casquillo(i) + bombillo(i, .5)).join(""));
  const encendidas = cual => url(160, 34, cual.map(i => `<radialGradient id="g${i}"><stop offset="0" stop-color="${COLORES[i]}" stop-opacity=".9"/><stop offset="1" stop-color="${COLORES[i]}" stop-opacity="0"/></radialGradient><circle cx="${20 + i * 40}" cy="18" r="14" fill="url(#g${i})"/>${bombillo(i, 1)}<circle cx="${18.5 + i * 40}" cy="15.5" r="1.4" fill="#fff" opacity=".8"/>`).join(""));
  // Copos repartidos siempre igual (sin azar de verdad) y lejos de los bordes, para que el mosaico no se note.
  function copos(lado, n, r0, r1, op, semilla) {
    let s = semilla; const az = () => (s = (s * 16807) % 2147483647) / 2147483647;
    let c = ""; for (let i = 0; i < n; i++) { const r = r0 + az() * (r1 - r0); c += `<circle cx="${(4 + az() * (lado - 8)).toFixed(1)}" cy="${(4 + az() * (lado - 8)).toFixed(1)}" r="${r.toFixed(1)}" fill="#fff" stroke="#9db8e0" stroke-width=".4" opacity="${(op * (.6 + az() * .4)).toFixed(2)}"/>`; }
    return url(lado, lado, c);
  }
  const NIEVE_TARJETA = url(120, 16, `<path d="M0 0H120V5C112 5 110 11 102 11S92 4 80 6S68 15 59 13S50 4 38 6S24 12 16 10S6 4 0 5Z" fill="#f4f8ff"/>`);
  const NIEVE_MENU = url(236, 20, `<path d="M0 20V11C20 3 42 4 66 10S112 14 140 7S200 3 236 11V20Z" fill="#f4f8ff"/><path d="M0 20V17C50 11 90 18 130 15S200 12 236 17V20Z" fill="#dbe7fa"/>`, ' preserveAspectRatio="none"');
  const GORRO = url(40, 34, `<path d="M6 26C8 12 18 3 27 5C33 6 36 12 36 18L31 14C31 18 31 22 32 26Z" fill="#d92d36"/><path d="M12 22C15 13 20 8 27 7" fill="none" stroke="#ff6b70" stroke-width="2" stroke-linecap="round"/><rect x="3" y="24" width="33" height="8" rx="4" fill="#fff"/><circle cx="35.5" cy="19" r="4.2" fill="#fff"/>`);
  const ACEBO = url(44, 40, `<path d="M22 22C16 12 8 14 3 8C3 18 4 22 9 24C6 27 8 29 6 33C14 33 20 30 22 22Z" fill="#1f8a47"/><path d="M22 22C28 12 36 14 41 8C41 18 40 22 35 24C38 27 36 29 38 33C30 33 24 30 22 22Z" fill="#2aa457"/><path d="M5 10L20 23M39 10L24 23" stroke="#14602f" stroke-width="1" fill="none"/><g fill="#e5383b"><circle cx="18" cy="23" r="4.5"/><circle cx="26" cy="23" r="4.5"/><circle cx="22" cy="17" r="4.5"/></g><g fill="#fff" opacity=".7"><circle cx="16.5" cy="21.5" r="1.2"/><circle cx="24.5" cy="21.5" r="1.2"/><circle cx="20.5" cy="15.5" r="1.2"/></g>`);
  const bolas = (l, clase) => `<g class="${clase}">` + l.map(([x, y, i]) => `<circle cx="${x}" cy="${y}" r="5" fill="${COLORES[i]}" opacity=".3"/><circle cx="${x}" cy="${y}" r="2.4" fill="${COLORES[i]}"/>`).join("") + "</g>";
  const ARBOL = `<svg viewBox="0 0 64 80" width="64" height="80"><rect x="28" y="66" width="8" height="9" rx="1.5" fill="#7a4a26"/><g fill="#1f7a43" stroke="#2f9a59" stroke-width="1" stroke-linejoin="round"><path d="M32 40L58 68H6Z"/><path d="M32 25L52 52H12Z"/><path d="M32 12L46 36H18Z"/></g><path d="M32 2l2.6 5.4 5.9.8-4.3 4.1 1 5.9-5.2-2.8-5.2 2.8 1-5.9-4.3-4.1 5.9-.8z" fill="#ffc94d"/>${bolas([[27, 29, 0], [40, 48, 1], [20, 62, 3], [38, 63, 0]], "rxn-a")}${bolas([[37, 31, 1], [23, 47, 2], [30, 57, 1], [48, 63, 2]], "rxn-b")}<ellipse cx="32" cy="76" rx="22" ry="3.5" fill="#f4f8ff"/></svg>`;

  /* ---------- estilo (todo cuelga de body.rxn) ---------- */
  const st = document.createElement("style");
  st.textContent = `
.rxn-capa,.rxn-nieve{pointer-events:none;display:none}
body.rxn .rxn-capa{display:block}
.rxn-luces{height:34px;overflow:hidden}
.rxn-luces i{position:absolute;inset:0;background-repeat:repeat-x;background-position:left top}
.rxn-luces .rxn-0{background-image:${APAGADAS}}
.rxn-luces .rxn-a{background-image:${encendidas([0, 2])};animation:rxnLuz 1.6s ease-in-out infinite alternate}
.rxn-luces .rxn-b{background-image:${encendidas([1, 3])};animation:rxnLuz 1.6s ease-in-out -1.6s infinite alternate}
svg .rxn-a{animation:rxnLuz 1.6s ease-in-out infinite alternate}
svg .rxn-b{animation:rxnLuz 1.6s ease-in-out -1.6s infinite alternate}
@keyframes rxnLuz{0%,25%{opacity:.15}75%,100%{opacity:1}}
body.rxn:not(.rxn-sin-nieve) .rxn-nieve{display:block;position:fixed;inset:0;overflow:hidden}
.rxn-nieve i{position:absolute;left:0;right:0;bottom:0;animation:rxnCae linear infinite;will-change:transform}
.rxn-nieve .rxn-1{top:-300px;background-image:${copos(300, 26, .9, 2.2, .85, 12345)};animation-duration:17s;--rxn-t:300px}
.rxn-nieve .rxn-2{top:-420px;background-image:${copos(420, 14, 2, 3.6, .6, 777)};animation-duration:30s;--rxn-t:420px}
@keyframes rxnCae{from{transform:translate3d(0,0,0)}to{transform:translate3d(0,var(--rxn-t),0)}}
.rxn-saludo{display:none}
body.rxn .rxn-saludo{display:block;margin:6px 0 0;font-weight:800;font-size:16px;color:var(--accent2);text-shadow:0 1px 3px rgba(0,0,0,.55);opacity:1}
body.rxn .rxn-saludo::before{content:"🎄 "}
body.rxn.rxn-quieta :is(.rxn-capa,.rxn-nieve) *{animation-play-state:paused!important}
body.rxn.rxn-luces-quietas :is(.rxn-luces i,svg g){animation:none!important;opacity:1}
html:is([data-rx-mov="no"],[data-rx-anim="no"]) body.rxn :is(.rxn-capa,.rxn-nieve) *{animation:none!important}
html[data-rx-calidad="baja"] body.rxn .rxn-nieve{display:none}
@media (prefers-reduced-motion:reduce){html:not([data-rx-mov="todo"]) body.rxn :is(.rxn-capa,.rxn-nieve) *{animation:none!important}}
` + (PC ? `
.rxn-luces{position:fixed;left:0;right:0;top:0;z-index:2}
.rxn-nieve{z-index:0}
body.rxn .app :is(.lateral,.principal){padding-top:30px}
body.rxn .app .principal .barra-sup{padding-top:6px}
body.rxn .lateral,body.rxn .logo{position:relative}
body.rxn .logo::before{content:"";position:absolute;left:3px;top:-13px;width:34px;height:29px;background:${GORRO} center/contain no-repeat;transform:rotate(-20deg);z-index:2;pointer-events:none}
body.rxn .lateral::after{content:"";position:absolute;left:0;right:0;bottom:0;height:18px;background:${NIEVE_MENU} left bottom/100% 100% no-repeat;z-index:-1;pointer-events:none;opacity:.92}
body.rxn .nav-hueco{position:relative;min-height:0;container-type:size}
.rxn-arbol{position:absolute;left:50%;bottom:6px;margin-left:-32px;line-height:0}
@container (max-height:92px){.rxn-arbol{visibility:hidden}}
body.rxn :is(.tarjeta.heroe,.cab-juego)::after{content:"";position:absolute;left:0;right:0;top:0;height:16px;background:${NIEVE_TARJETA} left top/120px 16px repeat-x;pointer-events:none;z-index:2}
body.rxn #iniNovedades{position:relative}
body.rxn #iniNovedades::after{content:"";position:absolute;right:6px;bottom:4px;width:38px;height:35px;background:${ACEBO} center/contain no-repeat;pointer-events:none}
` : `
.rxn-nieve{z-index:-1}
.rxn-nieve .rxn-2{display:none}
body.rxn #barra{position:relative;padding-bottom:34px}
body.rxn #barra .rxn-luces{position:absolute;left:0;right:0;bottom:0;pointer-events:none}
body.rxn #conectar{position:relative}
body.rxn #conectar .rxn-luces{position:absolute;left:0;right:0;top:env(safe-area-inset-top,0px);margin:0}
body.rxn :is(#barra,#conectar .logo)::before{content:"";flex:none;align-self:flex-start;pointer-events:none;z-index:1;background:${GORRO} center/contain no-repeat;transform:rotate(-20deg)}
body.rxn #barra::before{width:24px;height:20px;margin:-10px -32px 0 0}
body.rxn #conectar .logo::before{width:46px;height:39px;margin:-16px -58px 0 0}
body.rxn .vista>.rxn-saludo{margin:0 0 10px;text-align:center}
body.rxn.jugando :is(.rxn-capa,.rxn-nieve){display:none}
@media (orientation:landscape) and (max-height:500px){body.rxn #conectar .rxn-luces{display:none}body.rxn #barra{padding-bottom:22px}body.rxn #barra .rxn-luces{height:22px}body.rxn .rxn-luces i{background-size:104px 22px}body.rxn #conectar .logo::before{width:30px;height:26px;margin:-8px -42px 0 0}}
`);
  document.head.append(st);

  /* ---------- piezas ---------- */
  const capa = (clase, html) => { const e = document.createElement("div"); e.className = clase; e.setAttribute("aria-hidden", "true"); e.innerHTML = html; return e; };
  const luces = capa("rxn-capa rxn-luces", '<i class="rxn-0"></i><i class="rxn-a"></i><i class="rxn-b"></i>');
  const nieve = capa("rxn-nieve", '<i class="rxn-1"></i><i class="rxn-2"></i>');
  const fondo = document.getElementById("fondo");
  fondo ? fondo.after(nieve) : document.body.prepend(nieve);
  if (PC) {
    document.body.append(luces);
    document.querySelector(".nav-hueco")?.append(capa("rxn-capa rxn-arbol", ARBOL));
  } else {
    document.getElementById("barra")?.append(luces);
    document.getElementById("conectar")?.append(luces.cloneNode(true));
  }

  // El saludo va bajo el título de Inicio; el Inicio se vuelve a dibujar solo, así que se repone.
  function ponerSaludo() {
    const sitios = PC ? [document.querySelector("#pag-inicio .rxi-cab h1")?.parentElement || document.querySelector("#pag-inicio .cabecera-inicio > div")]
      : [...document.querySelectorAll('#vistas > :is([data-vista="telefono"],[data-vista="jugar"])')];
    for (const s of sitios) {
      if (!s) continue;
      let p = s.querySelector(":scope > .rxn-saludo");
      if (!p) { p = document.createElement("p"); p.className = "rxn-saludo"; PC ? s.append(p) : s.prepend(p); }
      // Solo si cambió: el traductor de la app reescribe el texto y no hay que pisarlo en bucle.
      if (p.dataset.es !== saludo()) p.textContent = p.dataset.es = saludo();
    }
  }

  function colores() {
    const b = document.body;
    if (!activa || v["nav.colores"] === false) return;
    if ((v["col.paleta"] || "auto") !== "auto" || (v["ui.acento"] || "auto") !== "auto" || (v["col.acento2"] || "auto") !== "auto") return;
    // En el PC el botón es rojo liso y lleva letra blanca; en el celular se degrada a naranja y la lleva oscura.
    const rojo = PC ? "#d62f33" : "#e5383b", sobre = PC ? "#ffffff" : "#0b0714";
    Object.entries({ "--accent": rojo, "--accent2": "#ffc94d", "--on-accent": sobre, "--glow": "0 0 24px rgba(229,56,59,.45)" }).forEach(([k, x]) => b.style.setProperty(k, x));
  }

  const pausa = () => document.body.classList.toggle("rxn-quieta", enJuego || document.hidden || !document.hasFocus());

  function aplicar(nuevo) {
    if (nuevo) v = nuevo;
    const antes = activa, modo = v["nav.modo"] || "auto", cl = document.body.classList;
    activa = modo === "si" || (modo !== "no" && temporada(hoy()));
    cl.toggle("rxn", activa);
    cl.toggle("rxn-sin-nieve", v["nav.nieve"] === false || !!v["nav.ahorro"]);
    cl.toggle("rxn-luces-quietas", v["nav.luces"] === "quietas" || !!v["nav.ahorro"]);
    // En el celular el color copiado del PC manda, y al apagar se quitan los de Navidad.
    if (!PC) {
      if (antes && !v["col.acento"]) ["--accent", "--accent2", "--on-accent", "--glow"].forEach(k => document.body.style.removeProperty(k));
      if (v["col.acento"]) document.body.style.setProperty("--accent", v["col.acento"]); else colores();
    } else colores();
    if (activa) {
      ponerSaludo();
      const raiz = document.getElementById(PC ? "pag-inicio" : "vistas");
      if (!vigia && raiz && PC) { vigia = new MutationObserver(ponerSaludo); vigia.observe(raiz, { childList: true, subtree: true }); }
    } else { vigia?.disconnect(); vigia = null; }
    pausa();
    if (antes !== activa) root.RexCompanero?.pintarGorro?.();
  }

  document.addEventListener("visibilitychange", () => { pausa(); if (!document.hidden) revisar(); });
  addEventListener("blur", pausa);
  addEventListener("focus", () => { pausa(); revisar(); });
  // Si REX quedó abierto y cambió el día, se pone o se quita al volver.
  let dia = hoy().toDateString();
  function revisar() { const d = hoy().toDateString(); if (d !== dia) { dia = d; PC && root.RexColores && root.RexAjustes?.v ? (root.RexColores.aplicar(root.RexAjustes.v), aplicar(root.RexAjustes.v)) : aplicar(); } }
  // RexColores se repone solo al cambiar de estilo; los colores de Navidad van detrás de él.
  if (PC) addEventListener("load", () => document.addEventListener("rex-tema-cambiado", colores));

  root.RexNavidad = { aplicar, activa: () => activa, saludo, juego: si => { enJuego = !!si; pausa(); } };

  const AJ = root.RexAjustes;
  if (PC && AJ) {
    AJ.sumarAjuste({ k: "nav.modo", c: "apariencia", t: "opciones", e: "Decoración de Navidad", d: "Lucecitas, nieve y gorritos. «En su época» va del 1 de diciembre al 6 de enero.", def: "auto", ops: [["auto", "En su época"], ["si", "Siempre"], ["no", "Nunca"]] });
    AJ.sumarAjuste({ k: "nav.nieve", c: "apariencia", t: "interruptor", e: "Nieve", d: "Copos que caen en Navidad, detrás de los menús.", def: true });
    AJ.sumarAjuste({ k: "nav.colores", c: "apariencia", t: "interruptor", e: "Colores de Navidad", d: "Rojo y dorado, si no elegiste tus propios colores.", def: true });
    AJ.sumarAjuste({ k: "nav.luces", c: "apariencia", t: "opciones", e: "Lucecitas", d: "Cómo se encienden las luces de Navidad.", def: "suaves", ops: [["suaves", "Suaves"], ["quietas", "Quietas"]] });
    addEventListener("load", () => aplicar(AJ.v || null));
  }
})(window);
