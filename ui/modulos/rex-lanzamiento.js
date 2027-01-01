// REX · Copyright (C) 2026 CAZU · Licencia GPL-3.0-or-later (ver LICENSE).
// Regalo de lanzamiento «Despegue»: quien entra a REX durante el lanzamiento abre una caja y se queda para siempre con
// seis cosas (en el celular, fondo y colores). Sirve en el PC y en el celular (copia idéntica en android/movil y
// src-tauri/movil). Nace apagado: sin fecha, REX se ve igual que siempre.
const LANZAMIENTO = { inicio: "", dias: 30 }; // inicio "AAAA-MM-DD"; vacío = apagado
(function (root) {
  "use strict";
  const PC = !!document.querySelector(".lateral"), DIA = 86400000;
  const CEL = "rex.movil.lanzamiento", PRUEBA = "rex.lanzamiento";
  const OBJETOS = ["cohete", "cuadrodespegue", "g.casco"];
  const FONDO = ["despegue", "Despegue", "#ff7a3d,#141a38"], PALETA = ["despegue", "Despegue", "#ff7a3d", "#ffd166", "#141a38"];
  // Los colores sueltos de la paleta van antes que ella: con Ajustes sin abrir nadie los calcula solo, y con Ajustes
  // abierto la paleta, que llega la última, los deja como son.
  const colores = p => ({ "ui.acento": p ? p[2] : "auto", "col.acento2": p ? p[3] : "auto", "col.panel": p ? p[4] : "auto", "col.texto": "auto", "col.paleta": p ? p[0] : "auto" });
  const tr = s => (root.RexIdioma?.t ? root.RexIdioma.t(s) : s);
  const el = (tag, clase, texto) => { const e = document.createElement(tag); if (clase) e.className = clase; if (texto) e.textContent = texto; return e; };
  const avisa = t => (root.aviso || root.REX?.aviso)?.(tr(t));

  /* ---------- fechas ---------- */
  function ajuste() {
    try { const x = JSON.parse(localStorage.getItem(PRUEBA) || "null"); if (x && typeof x === "object") return x; } catch (e) {}
    return LANZAMIENTO;
  }
  /** Días que quedan después de hoy (0 = último día), o -1 si está apagado. Cuenta días de calendario. */
  function quedan() {
    const x = ajuste(), m = /^(\d{4})-(\d\d)-(\d\d)$/.exec(x.inicio || ""), dias = Math.floor(+x.dias);
    if (!m || !(dias > 0)) return -1;
    const ini = Date.UTC(+m[1], +m[2] - 1, +m[3]), f = new Date(ini);
    if (f.getUTCMonth() !== +m[2] - 1 || f.getUTCDate() !== +m[3]) return -1; // fecha que no existe
    const h = root.RexFiestas?.hoy?.() || new Date(), n = Math.round((Date.UTC(h.getFullYear(), h.getMonth(), h.getDate()) - ini) / DIA);
    return n >= 0 && n < dias ? dias - 1 - n : -1;
  }
  const activo = () => quedan() >= 0;
  const textoQuedan = n => (n === 0 ? tr("Último día") : n === 1 ? tr("Queda 1 día") : tr("Quedan {n} días").replace("{n}", n));

  /* ---------- estado: el perfil en el PC, localStorage en el celular ---------- */
  function estado() {
    if (PC) { const e = root.RexPremios?.estado(); return e ? (e.lanzamiento = e.lanzamiento || {}) : null; }
    try { const x = JSON.parse(localStorage.getItem(CEL) || "{}"); return x && typeof x === "object" ? x : {}; } catch (e) { return {}; }
  }
  function anotar(cambios) {
    const x = estado(); if (!x) return;
    Object.assign(x, cambios);
    if (PC) root.RexPremios.cambio(); else try { localStorage.setItem(CEL, JSON.stringify(x)); } catch (e) {}
  }
  const tiene = () => !!estado()?.t;
  const pendiente = () => { const x = estado(); return !!x && !x.t && activo(); };
  /** Cobra el regalo. Se anota antes de dar nada: dos clics no dan dos. */
  function cobrar() {
    if (!pendiente()) return null;
    const t = Date.now(); anotar({ t });
    if (PC) { const e = root.RexPremios.estado(); for (const id of OBJETOS) if (!e.tengo[id]) e.tengo[id] = t; }
    sincronizar(); ponerBoton(); quitarRecordatorio();
    return { t };
  }

  /* ---------- lo que se ve solo si se tiene ---------- */
  function enLista(l, si, ficha, es) {
    const i = l.findIndex(es);
    if (si && i < 0) l.push(ficha); // al final: los idiomas traducen las opciones por su posición
    if (!si && i >= 0) l.splice(i, 1);
  }
  function listas() {
    const si = tiene();
    if (!PC) {
      const l = root.RexMovilDiseno?.FONDOS; if (l) enLista(l, si, FONDO.slice(0, 2), x => x[0] === "despegue");
      return;
    }
    root.RexPremios?.lanzamiento(si || activo(), si);
    document.documentElement.classList.toggle("rxl-mio", si); // marco de la foto en Inicio, que se vuelve a pintar sola
    const F = root.RexFondos, ficha = F?.regalo;
    if (ficha) enLista(F.lista, si, ficha, x => x.id === "despegue");
    const cat = k => root.RexAjustes?.catalogo?.find(a => a.k === k);
    const fondos = cat("fondo.id"), paletas = cat("col.paleta");
    if (fondos) enLista(fondos.ops, si, FONDO, x => x[0] === "despegue");
    if (paletas) enLista(paletas.ops, si, PALETA, x => x[0] === "despegue");
    const caja = document.getElementById("listaFondos"); if (!caja) return;
    let b = caja.querySelector('[data-escena="despegue"]');
    if (!si) return b?.remove();
    if (b) return;
    b = el("button", "tema"); b.type = "button"; b.dataset.escena = "despegue";
    const m = el("div", "muestra"); m.style.background = "#141a38 url(capturas/despegue.jpg) center/cover";
    b.append(m, el("div", "nombre", "Despegue"));
    b.onclick = () => { root.escena?.("despegue"); caja.querySelectorAll("[data-escena]").forEach(x => x.classList.toggle("activo", x === b)); avisa("Fondo: Despegue"); };
    b.classList.toggle("activo", typeof PREF !== "undefined" && PREF.escena === "despegue"); // eslint-disable-line no-undef
    caja.insertBefore(b, caja.querySelector('[data-escena="propio"]'));
  }
  /** Quien no tiene el regalo no se queda con el fondo puesto (otro perfil, una copia importada). */
  function limpiar() {
    if (tiene()) return;
    if (!PC) { if (root.RexMovilDiseno?.config().fondo === "despegue") root.RexMovilDiseno.poner({ fondo: "agujero" }); return; }
    const v = root.RexAjustes?.v, cambios = {};
    if (v?.["fondo.id"] === "despegue") cambios["fondo.id"] = "";
    if (v?.["col.paleta"] === "despegue") Object.assign(cambios, colores());
    if (Object.keys(cambios).length) root.RexAjustar?.(cambios);
    /* eslint-disable no-undef */
    if (typeof PREF !== "undefined" && PREF.escena === "despegue") root.escena?.("estilo");
    const p = root.RexPremios.perfil();
    if (p?.prefs?.fondo === "despegue" && typeof PREF !== "undefined") { p.prefs.fondo = PREF.tema; root.RexPremios.cambio(); }
  }
  let listo = !PC, visto = "";
  const huella = () => `${PC ? root.RexPremios?.perfil?.()?.id : ""}|${activo()}|${tiene()}|${quedan()}`;
  /** Al entrar y al cambiar de perfil. */
  function sincronizar() {
    if (PC && !estado()) return;
    listo = true; listas(); limpiar(); visto = huella();
    if (PC) root.pintarPildora?.();
    ponerBoton();
  }

  /* ---------- botón en Inicio ---------- */
  const sitios = () => PC ? [document.querySelector("#pag-inicio .rxi-cab h1")?.parentElement || document.querySelector("#pag-inicio .cabecera-inicio > div")]
    : [...document.querySelectorAll('#vistas > [data-vista="telefono"], #vistas > [data-vista="jugar"]')];
  function ponerBoton() {
    const s = sitios().filter(Boolean), hay = listo && pendiente() && !!estado().visto;
    document.querySelectorAll(".rxl-regalo").forEach(x => { if (!hay || !s.includes(x.parentElement)) x.remove(); });
    if (!hay) return quitarRecordatorio();
    for (const d of s) {
      let b = d.querySelector(":scope > .rxl-regalo");
      if (!b) { b = el("button", (PC ? "boton" : "b primario ancho") + " rxl-regalo"); b.type = "button"; b.onclick = abrir; d.append(b); }
      const t = "🚀 Tu regalo de lanzamiento"; if (b.dataset.es !== t) b.textContent = b.dataset.es = t; // el traductor reescribe el texto
    }
  }

  /* ---------- ventana ---------- */
  let velo = null;
  const boton = (texto, clase, hacer) => { const b = el("button", "rxl-b " + clase, tr(texto)); b.type = "button"; b.onclick = hacer; return b; };
  function dibujoDe(canvas, fallo) { const i = el("div", "rxl-arte"); if (canvas) i.append(canvas); else if (fallo) i.textContent = fallo; return i; }
  function cajaDibujo(ab) {
    const D = root.RexCasitaDibujos;
    return D?.COL_CAJA?.lanza ? D.lienzo(96, 84, 2, g => { g.translate(48, 80); D.cajaPremio("lanza", ab); }) : null;
  }
  // El celular no tiene los dibujos de la casita: la misma caja azul con lazo naranja, en SVG.
  const CAJA_SVG = '<svg viewBox="0 0 120 110" width="158" aria-hidden="true"><ellipse cx="60" cy="104" rx="48" ry="5" fill="#000" opacity=".3"/><rect x="18" y="48" width="84" height="54" rx="6" fill="#26356f" stroke="#16204a" stroke-width="3"/><rect x="12" y="34" width="96" height="20" rx="5" fill="#2f4288" stroke="#16204a" stroke-width="3"/><path d="M52 35h16v67H52z" fill="#ff7a3d"/><path d="M60 34C42 34 28 24 34 14c7-9 22 2 26 20C64 16 79 5 86 14c6 10-8 20-26 20z" fill="#ff7a3d" stroke="#c9561b" stroke-width="3"/></svg>';
  function ficha(arte, nombre, desc) {
    const f = el("div", "rxl-ficha"); f.append(arte, el("b", "", tr(nombre)), el("small", "", tr(desc))); return f;
  }
  function fichas() {
    const D = root.RexCasitaDibujos, mueble = (id, tipo, fallo) => dibujoDe(D?.dibujo(id, tipo, 3)?.c, fallo);
    const fondo = dibujoDe(); fondo.classList.add("rxl-foto");
    const colores = dibujoDe(); colores.classList.add("rxl-colores");
    for (const c of ["#141a38", "#5a2d6e", "#ff7a3d", "#ffd166"]) { const i = el("i"); i.style.background = c; colores.append(i); }
    const l = [ficha(fondo, "Fondo «Despegue»", "Fondo animado"), ficha(colores, "Colores «Despegue»", "Para toda la app")];
    if (!PC) return l;
    const nombre = root.RexPremios?.perfil?.()?.nombre || "R", marco = dibujoDe(); marco.append(el("span", "rxl-marco", nombre.trim().charAt(0).toUpperCase()));
    return [...l, ficha(dibujoDe(root.RexCompanero?.dibujoGorro?.("casco"), "👨‍🚀"), "Casco espacial", "Para cualquier mascota"),
      ficha(mueble("cohete", "piso", "🚀"), "Cohete", "Mueble de la Casita"), ficha(mueble("cuadrodespegue", "pared", "🖼"), "Cuadro del despegue", "Para la pared"),
      ficha(marco, "Primera tripulación", "Título y marco del perfil")];
  }
  async function ponerTodo() {
    if (!PC) { const d = root.RexMovilDiseno; d?.poner({ fondo: "despegue", ...(d.config().modo === "simple" && { modo: "imagen" }) }); return; }
    sincronizar();
    await root.RexAjustar?.({ "fondo.id": "despegue", ...colores(PALETA) });
    root.RexCompanero?.ponerGorro("casco");
    const e = root.RexPremios.estado(); e.titulo = "tripulacion"; root.RexPremios.cambio();
  }
  /** La ventana: caja cerrada y, al abrirla, lo que trae. Después y Escape no cobran nada. */
  async function abrir() {
    if (velo || !pendiente()) return ponerBoton();
    anotar({ visto: 1, ...(quedan() <= 3 && { recordado: 1 }) }); // con pocos días, esta ventana ya es el recordatorio
    quitarRecordatorio();
    const antes = document.activeElement;
    velo = el("div", "rxl-velo"); const c = el("div", "rxl-ventana"); let abierta = false;
    c.setAttribute("role", "dialog"); c.setAttribute("aria-modal", "true"); c.setAttribute("aria-label", tr("Regalo de lanzamiento"));
    const mio = velo;
    const cerrar = () => { removeEventListener("keydown", tecla, true); mio.remove(); velo = null; ponerBoton(); if (antes?.isConnected && antes !== document.body) antes.focus(); else document.querySelector(".rxl-regalo")?.focus(); };
    const tecla = ev => {
      if (ev.key === "Escape") { ev.preventDefault(); ev.stopPropagation(); cerrar(); }
      else if (ev.key === "Tab") { const l = [...mio.querySelectorAll("button")]; ev.preventDefault(); l[(l.indexOf(document.activeElement) + (ev.shiftKey ? l.length - 1 : 1)) % l.length].focus(); }
    };
    const pintarCerrada = () => {
      const cab = el("div", "rxl-cab"), caja = el("div", "rxl-caja"), d = cajaDibujo(0); if (d) caja.append(d); else caja.innerHTML = CAJA_SVG;
      cab.append(caja);
      const cuerpo = el("div", "rxl-cuerpo"), pie = el("div", "rxl-botones"), n = el("span", "rxl-quedan", textoQuedan(quedan()));
      const abre = boton("Abrir mi regalo", "rxl-si", () => { if (cobrar()) { abierta = true; pintarAbierta(); } else cerrar(); });
      pie.append(abre, boton("Después", "", cerrar), n);
      cuerpo.append(el("h2", "", tr("Llegaste al despegue de REX")),
        el("p", "", tr(PC ? "Gracias por estar desde el comienzo. Esta caja trae seis cosas para decorar tu REX, y solo se regala durante el lanzamiento."
          : "Aquí estrenas el fondo y los colores. Lo demás te espera en la Casita de tu PC.")));
      if (!PC) { const l = el("div", "rxl-fichas"); l.append(...fichas()); cuerpo.append(l); }
      cuerpo.append(pie);
      c.replaceChildren(cab, cuerpo); abre.focus();
    };
    const pintarAbierta = () => {
      const cuerpo = el("div", "rxl-cuerpo"), titulo = el("div", "rxl-titulo"), d = cajaDibujo(1), l = el("div", "rxl-fichas"), pie = el("div", "rxl-botones");
      if (d) titulo.append(d);
      titulo.append(el("h2", "", tr("Todo esto ya es tuyo")));
      l.append(...fichas());
      const pon = boton("Ponérmelo todo", "rxl-si", async () => { cerrar(); await ponerTodo(); avisa("REX ya va de estreno."); });
      pie.append(pon, boton(PC ? "Guardarlo en mi Casita" : "Guardar para después", "", () => { cerrar(); avisa(PC ? "Guardado en tu Casita." : "Guardado en tus fondos."); }));
      cuerpo.append(titulo, l, pie); c.replaceChildren(cuerpo); pon.focus();
      root.RexVivos?.confeti?.(); root.RexSonidos?.logro?.();
    };
    addEventListener("keydown", tecla, true);
    velo.append(c); document.body.append(velo);
    // Los dibujos de la casita se cargan la primera vez que se entra: aquí se piden antes de pintar.
    try { await root.RexCasita?.cargar?.(); } catch (e) { console.warn("lanzamiento", e); }
    if (velo === mio && !abierta) pintarCerrada();
  }

  /* ---------- recordatorio ---------- */
  function quitarRecordatorio() { document.querySelector(".rxl-aviso")?.remove(); }
  function recordar() {
    anotar({ recordado: 1 });
    const a = el("div", "rxl-aviso"), t = el("div", ""); a.setAttribute("role", "status");
    t.append(el("b", "", tr("Tu regalo te espera.")), el("span", "", textoQuedan(quedan())));
    const x = boton("✕", "rxl-x", quitarRecordatorio); x.setAttribute("aria-label", tr("Cerrar"));
    a.append(t, boton("Abrirlo", "rxl-si", abrir), x); document.body.append(a);
  }

  /* ---------- cuándo sale solo ---------- */
  const visible = e => e.getClientRects().length > 0 && getComputedStyle(e).visibility !== "hidden";
  function ocupado() {
    if (document.hidden || document.body.classList.contains("jugando")) return true;
    if (typeof jugando !== "undefined" && jugando.size > 0) return true; // eslint-disable-line no-undef
    return [...document.querySelectorAll('[role="dialog"], [aria-modal="true"], dialog[open], .rxp-capa, .rxtu-capa, .rxb, .rxb-cortina, #rex-idioma-elegir')].some(visible);
  }
  let libres = 0;
  function mirar() {
    if (!listo || document.hidden) return;
    const igual = huella() === visto; if (igual && !pendiente()) return; // apagado o ya abierto: nada que mirar
    if (!igual) { listas(); visto = huella(); ponerBoton(); }
    else ponerBoton();
    if (!pendiente()) return;
    const x = estado(), toca = !x.visto || (!x.recordado && quedan() <= 3 && !document.querySelector(".rxl-aviso"));
    // Dos vueltas libres seguidas: así la bienvenida, las preguntas o el aviso de versión salen primero.
    libres = toca && !ocupado() ? libres + 1 : 0;
    if (libres < 2) return;
    libres = 0;
    if (!x.visto) abrir(); else recordar();
  }

  /* ---------- estilo ---------- */
  const st = document.createElement("style");
  st.textContent = `
.rxl-velo{position:fixed;top:0;right:0;bottom:0;left:0;z-index:8900;display:grid;place-items:center;background:rgba(7,8,26,.78);padding:16px}
.rxl-ventana{width:min(780px,100%);max-height:calc(100vh - 32px);overflow:auto;background:#141a38;color:#f4f1ff;border:1px solid #56609f;border-radius:24px;box-shadow:0 30px 80px rgba(0,0,0,.6);text-align:left}
.rxl-cab{position:relative;height:min(290px,34vh);background:#0c1130 url(${PC ? "capturas" : "fondos"}/despegue.jpg) ${PC ? "50% 78%" : "76% 60%"}/cover}
.rxl-caja{position:absolute;left:8%;bottom:4px;font-size:96px;line-height:1}
.rxl-caja svg{display:block}
.rxl-caja canvas{width:220px!important;height:auto!important;max-height:min(200px,28vh);object-fit:contain}
.rxl-cuerpo{padding:24px 32px 28px;display:flex;flex-direction:column;gap:12px}
.rxl-ventana h2{margin:0;font-size:32px;line-height:1.15;font-weight:800;text-align:left;color:#f4f1ff;display:block}
.rxl-ventana p{margin:0;font-size:16px;line-height:1.5;color:#b9bcdc}
.rxl-titulo{display:flex;align-items:center;gap:18px}.rxl-titulo canvas{width:104px!important;height:auto!important}
.rxl-fichas{display:grid;grid-template-columns:repeat(3,minmax(0,1fr));gap:12px}
.rxl-ficha{background:#1d2550;border:1px solid #323b72;border-radius:14px;padding:10px;display:flex;flex-direction:column;gap:4px;animation:rxlSale .45s cubic-bezier(.2,.9,.3,1.2) backwards}
.rxl-ficha:nth-child(2){animation-delay:.11s}.rxl-ficha:nth-child(3){animation-delay:.22s}.rxl-ficha:nth-child(4){animation-delay:.33s}.rxl-ficha:nth-child(5){animation-delay:.44s}.rxl-ficha:nth-child(6){animation-delay:.55s}
.rxl-ficha b{font-size:15px;line-height:1.3}.rxl-ficha small{font-size:13px;color:#b9bcdc}
.rxl-arte{height:88px;display:flex;align-items:center;justify-content:center;border-radius:10px;overflow:hidden;background:#0c1130;font-size:44px;margin-bottom:4px}
.rxl-arte canvas{max-height:80px;max-width:90%;min-height:56px;object-fit:contain}
.rxl-foto{background:#0c1130 url(${PC ? "capturas" : "fondos"}/despegue.jpg) center/cover}
.rxl-colores{align-items:stretch}.rxl-colores i{flex:1}
.rxl-marco{width:52px;height:52px;box-sizing:border-box;border-radius:50%;border:5px solid #ff7a3d;outline:2px solid #ffd166;outline-offset:2px;background:#26356f;display:grid;place-items:center;font-size:22px;font-weight:800}
.rxl-botones{display:flex;flex-wrap:wrap;gap:12px;align-items:center;margin-top:8px}
.rxl-b{border:1px solid #56609f;border-radius:12px;min-height:48px;padding:0 20px;background:#1d2550;color:#f4f1ff;font-family:inherit;font-size:16px;font-weight:600;cursor:pointer}
.rxl-b.rxl-si{border-color:#ff7a3d;background:#ff7a3d;color:#1d0a02;font-weight:700}
.rxl-b:focus-visible{outline:3px solid #ffd166;outline-offset:3px}
.rxl-quedan{margin-left:auto;font-weight:600;color:#ffd166}
.rxl-aviso{position:fixed;z-index:8800;right:24px;bottom:56px;width:min(372px,calc(100% - 24px));box-sizing:border-box;padding:14px;background:#141a38;color:#f4f1ff;border:1px solid #56609f;border-radius:18px;display:flex;flex-wrap:wrap;align-items:center;gap:12px;box-shadow:0 12px 40px rgba(0,0,0,.5)}
.rxl-aviso>div{flex:1;display:grid;gap:2px;min-width:150px}.rxl-aviso span{color:#ffd166}
.rxl-aviso .rxl-x{padding:0;width:40px;min-height:40px}
.rxl-regalo{margin:8px 8px 0 0;display:inline-block}
.rxp-av.rxp-trip,html.rxl-mio .rxi-av{box-sizing:border-box;border:3px solid #ff7a3d;outline:2px solid #ffd166;outline-offset:1px}
@keyframes rxlSale{from{opacity:0;transform:translateY(26px) scale(.9)}}
html:is([data-rx-mov="no"],[data-rx-anim="no"]) .rxl-ficha{animation:none}
@media (prefers-reduced-motion:reduce){html:not([data-rx-mov="todo"]) .rxl-ficha{animation:none}}
` + (PC ? `@media (max-width:620px){.rxl-fichas{grid-template-columns:repeat(2,minmax(0,1fr))}}` : `
.rxl-velo{place-items:end center;padding:0}
.rxl-ventana{width:min(560px,100%);max-height:94vh;border-radius:26px 26px 0 0;border-width:1px 0 0}
.rxl-cab{height:min(210px,26vh)}.rxl-caja canvas{width:158px!important}
.rxl-cuerpo{padding:20px 22px calc(24px + env(safe-area-inset-bottom,0px))}
.rxl-ventana h2{font-size:26px}
.rxl-fichas{grid-template-columns:1fr 1fr}
.rxl-botones .rxl-b{flex:1 1 100%}.rxl-quedan{margin:0 auto}
.rxl-aviso{right:12px;bottom:calc(96px + env(safe-area-inset-bottom,0px))}
body.jugando .rxl-aviso{display:none}
@media (orientation:landscape) and (max-height:500px){.rxl-cab{display:none}}
`);
  document.head.append(st);

  root.RexLanzamiento = { activo, quedan, pendiente, cobrar, abrir, sincronizar, tiene };

  // En el celular no hay perfiles: se sincroniza al cargar (cuando ya están todos los módulos).
  if (!PC) { if (document.readyState === "complete") sincronizar(); else addEventListener("DOMContentLoaded", sincronizar); }
  setInterval(mirar, 1500);
})(window);
