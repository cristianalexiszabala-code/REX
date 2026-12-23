/*! REX Actualizar v2.0 · avisa cuando hay una versión nueva en GitHub Releases.
 *  Está APAGADO hasta que REX tenga repositorio: escribe "dueño/repositorio" en
 *  ui/actualizar.json → { "repo": "usuario/rex" }. No usa claves.
 *  Cada vez que se abre REX mira la última versión publicada y, si es más nueva que la
 *  instalada, pregunta «¿Quieres actualizar REX?» y la deja a la vista en Inicio y en el menú.
 */
(function (root) {
  "use strict";
  const num = v => String(v || "").replace(/^v/i, "").split(/[.-]/).map(x => parseInt(x, 10) || 0);
  const mayor = (a, b) => { const x = num(a), y = num(b); for (let i = 0; i < Math.max(x.length, y.length); i++) { if ((x[i] || 0) !== (y[i] || 0)) return (x[i] || 0) > (y[i] || 0); } return false; };

  // Dentro de REX lo hace Rust (actualizador.rs): baja el instalador del propio repositorio,
  // comprueba su huella SHA-256 y lo abre. Aquí solo se pregunta y se muestra. Con una versión pendiente hay tres sitios:
  //  · la ventana «¿Quieres actualizar REX?», una vez cada vez que se abre REX
  //  · la tarjeta de arriba en Inicio y el botón del menú, que se quedan hasta actualizar
  const esc = s => String(s ?? "").replace(/[&<>"']/g, m => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", "\"": "&quot;", "'": "&#39;" })[m]);
  const CSS = `
  .rxu-det{display:flex;gap:5px;flex-wrap:wrap;margin:0 0 8px;font-size:14px;color:var(--muted,#a99cc4)}
  .rxu-notas{max-height:38vh;overflow:auto;margin:12px 0 0;padding:12px 14px;border-radius:var(--radius-sm,10px);border:1px solid var(--line,rgba(255,255,255,.14));white-space:pre-wrap;font-size:14px;line-height:1.5}
  .rxu-notas code{white-space:pre-wrap;overflow-wrap:anywhere}
  .rxu-av{margin-top:12px;font-size:13.5px;color:var(--text,#f3eefe)} .rxu-av .barra{margin-top:6px}
  #iniActualizar{display:flex;align-items:center;gap:12px 16px;flex-wrap:wrap;margin-bottom:18px;border-color:var(--accent)}
  #iniActualizar[hidden],#navActualizar[hidden],.rxu-notas[hidden],.rxu-av[hidden],.rxu-av .barra[hidden]{display:none}
  #iniActualizar>div:first-child{flex:1 1 240px} #iniActualizar h2{margin:0 0 2px} #iniActualizar .rxu-det{margin:0} #iniActualizar .botones{margin:0} #iniActualizar .rxu-av{flex:1 1 100%;margin:0}
  #navActualizar{width:100%;background:var(--accent);color:var(--on-accent);margin-top:8px}
  #navActualizar:hover{color:var(--on-accent);transform:none;filter:brightness(1.08)}
  @media (max-height:690px){.lateral:has(#navActualizar:not([hidden])){padding-block:12px}.lateral:has(#navActualizar:not([hidden])) .logo{padding-bottom:10px}}`;
  let hay = null, ofrecida = "", enCurso = false, prog = { txt: "", pct: null }, reloj = 0;
  const cual = r => r.instalable ? "Actualizar" : "Ver la descarga";
  const detalle = r => `<div class="rxu-det"><span>Tienes la</span><span>${esc(r.actual)}</span>${r.megas ? `<span>·</span><span>${esc(r.megas)} MB</span>` : ""}</div>`;
  const AVANCE = `<div class="rxu-av" role="status" hidden><span></span><div class="barra" hidden><i></i></div></div>`;

  // El avance se ve igual en la ventana y en la tarjeta de Inicio.
  function pintarAvance(x) {
    if (x) prog = { txt: "", pct: null, ...x };
    document.querySelectorAll(".rxu-av").forEach(c => {
      c.hidden = !prog.txt; c.firstChild.textContent = prog.txt;
      const b = c.querySelector(".barra"); b.hidden = prog.pct == null; b.firstChild.style.width = (prog.pct || 0) + "%";
    });
    document.querySelectorAll("[data-rxu-si]").forEach(b => (b.disabled = enCurso));
    const no = document.querySelector("#rex-act [data-no]"); if (no) no.textContent = enCurso ? "Ocultar" : "Ahora no"; // cerrar no corta la descarga
  }
  let oyendo = false;
  function oir() {
    if (oyendo) return; oyendo = true;
    root.__TAURI__.event.listen("actualizacion-progreso", e => {
      const p = e.payload || {}, pct = p.total ? Math.round(p.hechos / p.total * 100) : null;
      if (p.fase === "error") { enCurso = false; return pintarAvance({ txt: String(p.error || "Algo falló") }); }
      enCurso = true;
      pintarAvance(p.fase === "instalando" ? { txt: "Instalando… REX se cerrará y volverá a abrirse.", pct: 100 } : { txt: pct == null ? "Bajando…" : `Bajando… ${pct} %`, pct });
    });
  }
  async function instalar() {
    if (!hay || enCurso) return;
    const inv = root.__TAURI__.core.invoke;
    try {
      if (!hay.instalable) return await inv("actualizacion_pagina");
      oir(); enCurso = true; pintarAvance({ txt: "Preparando…" });
      await inv("actualizacion_instalar");
    } catch (e) { enCurso = false; pintarAvance({ txt: String(e) }); }
  }

  /* ---------- la ventana ---------- */
  function preguntar(conNotas) {
    if (!hay || document.getElementById("rex-act")) return;
    const r = hay, antes = document.activeElement, f = document.createElement("div");
    f.id = "rex-act"; f.className = "rxd-fondo";
    f.innerHTML = `<div class="rxd-caja ancha" role="dialog" aria-modal="true" aria-labelledby="rxuT">
      <h3 id="rxuT">¿Quieres actualizar REX?</h3>
      <div class="rxu-det"><span>Hay una nueva versión:</span><b style="color:var(--text)">${esc(r.version)}</b></div>${detalle(r)}
      <p>Tus juegos, partidas y ajustes se quedan como están.</p>
      <div class="rxu-notas" data-no-traducir tabindex="0" hidden>${r.notas ? (root.RexActualizaciones?.md || esc)(r.notas) : "Esta versión no trae notas."}</div>${AVANCE}
      <div class="rxd-bot"><button data-no>Ahora no</button><button data-nov aria-expanded="false">Ver novedades</button><button class="si" data-rxu-si>${cual(r)}</button></div></div>`;
    const notas = f.querySelector(".rxu-notas"), nov = f.querySelector("[data-nov]");
    const verNotas = v => { notas.hidden = !v; nov.textContent = v ? "Ocultar novedades" : "Ver novedades"; nov.setAttribute("aria-expanded", v); };
    const cerrar = () => { document.removeEventListener("keydown", tecla, true); f.remove(); antes?.focus?.(); };
    const tecla = e => {
      if (e.key === "Escape") { e.preventDefault(); e.stopPropagation(); cerrar(); }
      else if (e.key === "Tab") { // el foco no sale de la ventana
        const b = [...f.querySelectorAll("button:not(:disabled), .rxu-notas:not([hidden])")], i = b.indexOf(document.activeElement);
        e.preventDefault(); b[(i + (e.shiftKey ? b.length - 1 : 1)) % b.length].focus();
      }
    };
    f.querySelector("[data-no]").onclick = cerrar;
    nov.onclick = () => verNotas(notas.hidden);
    f.querySelector("[data-rxu-si]").onclick = instalar;
    f.onclick = e => { if (e.target === f) cerrar(); };
    document.addEventListener("keydown", tecla, true);
    document.body.append(f); verNotas(!!conNotas); pintarAvance();
    f.querySelector(".si").focus();
  }

  /* ---------- lo que se queda a la vista: tarjeta en Inicio y botón en el menú ---------- */
  function pintarFijos() {
    if (!document.getElementById("rxu-css")) { const st = document.createElement("style"); st.id = "rxu-css"; st.textContent = CSS; document.head.append(st); }
    let t = document.getElementById("iniActualizar"), n = document.getElementById("navActualizar");
    if (!hay) { if (t) t.hidden = true; if (n) n.hidden = true; return; }
    if (!t) { t = document.createElement("div"); t.id = "iniActualizar"; t.className = "tarjeta"; document.getElementById("rexInicio")?.before(t); }
    if (!n) {
      n = document.createElement("button"); n.id = "navActualizar"; n.className = "nav-item"; n.onclick = () => preguntar();
      n.innerHTML = `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 3v12m-5-5 5 5 5-5M4 21h16"/></svg><span>Actualizar REX</span>`;
      document.getElementById("pieOllama")?.before(n);
    }
    t.hidden = n.hidden = false; n.title = `REX ${hay.version}`;
    t.innerHTML = `<div><h2><span>Actualización lista:</span> <span>REX ${esc(hay.version)}</span></h2>${detalle(hay)}</div>
      <div class="botones"><button class="boton sec" data-nov>Ver novedades</button><button class="boton" data-rxu-si>${cual(hay)}</button></div>${AVANCE}`;
    t.querySelector("[data-nov]").onclick = () => preguntar(true);
    t.querySelector("[data-rxu-si]").onclick = instalar;
    pintarAvance();
  }

  // La ventana espera a que no haya nada encima (intro, preguntas, tutorial, otro diálogo) ni un juego abierto.
  function libre() {
    if (document.hidden || document.querySelector(".rxd-fondo") || root.RexVivos?.jugando?.()) return false;
    return !!document.elementFromPoint(innerWidth / 2, innerHeight / 2)?.closest(".app");
  }
  function ofrecer() {
    if (!hay || ofrecida === hay.version) return;
    if (!libre()) return setTimeout(ofrecer, 1500);
    ofrecida = hay.version; preguntar();
  }

  /** Mira cada vez que se abre REX y luego cada hora; si no hay internet, lo intenta de nuevo a los 2 minutos. */
  async function vigilar() {
    clearTimeout(reloj);
    let espera = 3600e3;
    if (root.RexAjustes?.v?.["not.actualizaciones"] !== false && !enCurso) try { await revisar(); } catch (e) { espera = 120e3; }
    clearTimeout(reloj); reloj = setTimeout(vigilar, espera);
  }

  async function revisar({ version, aviso, forzar, ya } = {}) {
    if (root.__TAURI__?.core) {
      const r = await root.__TAURI__.core.invoke("actualizacion_buscar");
      // Recién publicada, GitHub tarda en armar el instalador: hasta que esté no se avisa.
      const antes = hay?.version;
      hay = r.estado === "nueva" && (r.megas != null || forzar) ? r : null;
      if (hay || antes) pintarFijos();
      if (!hay) return r;
      if (ya || forzar) { ofrecida = r.version; preguntar(); if (ya) instalar(); }
      else { if (antes !== r.version) root.RexVivos?.avisoWindows?.(`Hay una nueva versión: REX ${r.version}`); ofrecer(); }
      return r;
    }
    let cfg = {};
    try { cfg = await (await fetch("actualizar.json", { cache: "no-store" })).json(); } catch (e) { return { estado: "apagado" }; }
    if (!cfg.repo || !/^[\w.-]+\/[\w.-]+$/.test(cfg.repo)) return { estado: "apagado" };
    const hoy = new Date().toISOString().slice(0, 10);
    if (!forzar && localStorage.getItem("rex-act-dia") === hoy) return { estado: "hoy-ya" };
    localStorage.setItem("rex-act-dia", hoy);
    const r = await fetch(`https://api.github.com/repos/${cfg.repo}/releases/latest`, { headers: { Accept: "application/vnd.github+json" } });
    if (!r.ok) return { estado: "error", detalle: r.status };
    const rel = await r.json();
    if (mayor(rel.tag_name, version)) {
      const url = rel.html_url;
      if (aviso) aviso(`🆕 Hay una versión nueva de REX: ${rel.tag_name}. Ábrela en Ajustes → Acerca de.`);
      return { estado: "nueva", version: rel.tag_name, url, notas: rel.body || "" };
    }
    return { estado: "al-dia" };
  }
  root.RexActualizar = { revisar, vigilar, mayor };
})(window);
