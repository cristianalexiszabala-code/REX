// REX · Copyright (C) 2026 CAZU · Licencia GPL-3.0-or-later (ver LICENSE).
// Pone un fondo de REX detrás de los iconos del escritorio de Windows. Pregunta cuál, cómo y por cuánto
// tiempo; después lo mueve un programa pequeño aparte (rex-fondo/), y REX se puede cerrar.
// RexFondoEscritorio.abrir() abre la ventana (Ajustes › Fondo).
(function (root) {
  "use strict";
  const T = root.__TAURI__, WIN = /Windows/i.test(navigator.userAgent);
  const inv = (c, a) => T ? (root.rexInvoke || T.core.invoke)(c, a) : Promise.reject("Modo demostración: abre REX en el PC.");
  const tr = s => (root.RexIdioma?.t ? RexIdioma.t(s) : s);
  const esc = s => String(s ?? "").replace(/[&<>"']/g, c => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" })[c]);
  const GUARDA = "rex.fondoEscritorio";

  // Todos se dibujan a la resolución de la pantalla. Tope de gráfica: rex-fondo lo mide y baja solo la nitidez o los cuadros para no pasarse.
  const CALIDAD = {
    ahorro: ["Ahorro", "Hasta 8 % de la gráfica", { escala: 1, fps: 15, tope_gpu: 8 }],
    media: ["Equilibrado", "Hasta 15 %", { escala: 1, fps: 24, tope_gpu: 15 }],
    alta: ["Más fluido", "Hasta 30 %", { escala: 1, fps: 60, tope_gpu: 30 }],
  };
  const TIEMPO = { h1: ["1 hora", 3600], h4: ["4 horas", 14400], apagar: ["Hasta apagar el PC", 0], siempre: ["Siempre", 0] };

  const css = document.createElement("style");
  css.textContent = `
.rfe .rxd-caja{width:min(660px,calc(100vw - 40px))}
.rfe h4{margin:16px 0 8px;font-size:13px;font-weight:600}
.rfe-ops{display:grid;gap:8px;grid-template-columns:repeat(auto-fit,minmax(120px,1fr))}
.rfe-ops label{position:relative;display:block;padding:10px 12px;border:1px solid var(--line);border-radius:var(--radius-sm,10px);cursor:pointer;font-size:14px;line-height:1.3}
.rfe-ops small{display:block;margin-top:3px;color:var(--muted);font-size:12px}
.rfe-ops input{position:absolute;opacity:0}
.rfe-ops label:hover{border-color:var(--accent)}
.rfe-ops label:has(:checked){border-color:var(--accent);background:color-mix(in srgb,var(--accent) 18%,transparent)}
.rfe-ops label:has(:focus-visible){outline:2px solid var(--accent2);outline-offset:2px}
.rfe-fondos{grid-template-columns:repeat(auto-fill,minmax(78px,1fr));max-height:190px;overflow:auto;padding:2px}
.rfe-fondos label{padding:0;overflow:hidden;font-size:12px}
.rfe-fondos i{display:block;height:52px;background:#000 center/cover}
.rfe-fondos span{display:block;padding:5px 8px;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
.rfe-ya{padding:12px 14px;border:1px solid var(--line);border-radius:var(--radius-sm,10px);font-size:14px;line-height:1.5}
.rfe-ya small{display:block;color:var(--muted);font-size:12.5px}
.rfe-cas{display:flex;flex-wrap:wrap;gap:0 22px}
.rfe [hidden]{display:none!important}`;
  document.head.appendChild(css);

  const base64 = b => new Promise((ok, mal) => { const r = new FileReader(); r.onload = () => ok(r.result.split(",")[1]); r.onerror = () => mal(r.error); r.readAsDataURL(b); });
  const recordado = () => { try { return JSON.parse(localStorage.getItem(GUARDA)) || {}; } catch { return {}; } };

  /** Lo que necesita rex-fondo: el shader tal como lo usa REX, los ajustes visuales y la foto si lleva. */
  async function armar(o, propio) {
    const id = o.fondo === "propio" ? ({ fuego: "imagenFuego", calma: "imagenCalma" }[PREF.fondoAnim] || "imagen") : o.fondo;
    const f = root.RexFondos.fuente(id), a = root.REX_FONDO_DATOS?.fondo()?.ajustes?.() || root.RexFondos.AJUSTES_DEF;
    const foto = o.fondo === "propio" ? propio : f.img ? await fetch("fondos/" + f.img).then(r => r.blob()) : null;
    const config = {
      fondo: id, glsl: f.glsl, tinte: f.tinte, suavizado: f.suavizado,
      brillo: a.brillo, contraste: a.contraste, saturacion: a.saturacion, tono: a.tono, vineta: a.vineta, grano: a.grano, luz_cursor: a.luzCursor,
      quieto: o.como === "quieto", raton: o.raton, pausa_bateria: o.bateria, ...CALIDAD[o.calidad][2],
      hasta: TIEMPO[o.tiempo][1] ? Math.floor(Date.now() / 1000) + TIEMPO[o.tiempo][1] : 0, siempre: o.tiempo === "siempre",
    };
    return { config, foto: foto ? await base64(foto) : null };
  }

  const num = n => (+n || 0).toLocaleString("es", { maximumFractionDigits: 1 });
  function gasto(e) {
    const a = e.ahora, ram = `${num(a.ram_mb)} MB ${tr("de RAM")}`;
    if (a.quieto) return `${ram} · ${tr("0 % de gráfica (imagen quieta)")}`;
    if (a.pausa) return `${ram} · ${tr("0 % de gráfica")} (${tr(a.pausa)})`;
    return `${ram} · ${num(a.uso_gpu)} % ${tr("de gráfica")} · ${Math.round(a.fps)} FPS`;
  }
  const hasta = c => c.siempre ? tr("Se pone solo al encender el PC.") : c.hasta ? `${tr("Se quita solo a las")} ${new Date(c.hasta * 1000).toLocaleTimeString("es", { hour: "numeric", minute: "2-digit" })}.` : tr("Se quita al apagar el PC.");

  const opciones = (n, l, v) => `<div class="rfe-ops" role="radiogroup">${Object.entries(l).map(([k, x]) => `<label><input type="radio" name="${n}" value="${k}"${k === v ? " checked" : ""}>${esc(tr(x[0]))}${typeof x[1] === "string" && x[1] ? `<small>${esc(tr(x[1]))}</small>` : ""}</label>`).join("")}</div>`;

  async function abrir() {
    if (document.querySelector(".rfe")) return;
    if (T && !WIN) return root.RexDialogo.avisar(tr("Por ahora el fondo del escritorio solo funciona en Windows."));
    const [propio, puesto] = await Promise.all([
      Promise.resolve(root.REX_FONDO_DATOS?.propio()).catch(() => null),
      inv("fondo_escritorio_estado").catch(() => null),
    ]);
    // rex-fondo muestra imágenes; los videos y GIF gastarían mucho más.
    const mio = /^image\/(png|jpeg|webp)$/.test(propio?.type || "") ? propio : null;
    const actual = root.REX_FONDO_DATOS?.fondo()?.info?.().fondo || "agujero";
    const o = { como: "vivo", calidad: "media", tiempo: "apagar", raton: true, bateria: true, ...recordado(), fondo: /^imagen/.test(actual) ? (mio ? "propio" : "agujero") : actual };
    const fondos = root.RexFondos.lista.map(f => [f.id, f.nombre, `capturas/${f.id}.jpg`]);
    const url = mio ? URL.createObjectURL(mio) : null;
    if (mio) fondos.unshift(["propio", "Mi imagen", url]);

    const antes = document.activeElement, f = document.createElement("div");
    f.className = "rxd-fondo rfe";
    f.innerHTML = `<form class="rxd-caja" role="dialog" aria-modal="true" aria-labelledby="rfeT">
      <h3 id="rfeT">${esc(tr("¿Poner un fondo de REX en tu escritorio?"))}</h3>
      <p>${esc(tr("Se verá detrás de tus iconos, aunque cierres REX. Tu fondo de Windows no se toca: al quitar el de REX vuelve a verse."))}</p>
      ${puesto ? `<div class="rfe-ya"><b>${esc(tr("Ya tienes uno puesto"))}</b> · <span class="gasto">${esc(gasto(puesto))}</span><small>${esc(hasta(puesto.config))}</small></div>` : ""}
      <h4>${esc(tr("Fondo"))}</h4>
      <div class="rfe-ops rfe-fondos" role="radiogroup">${fondos.map(([id, n, img]) => `<label><input type="radio" name="fondo" value="${id}"${id === o.fondo ? " checked" : ""}><i style="background-image:url(${img})"></i><span>${esc(tr(n))}</span></label>`).join("")}</div>
      <h4>${esc(tr("Cómo"))}</h4>
      ${opciones("como", { vivo: ["En movimiento", "Se para solo cuando una ventana lo tapa o juegas"], quieto: ["Quieto", "Como una foto: 0 % de gráfica"] }, o.como)}
      <div class="solo-vivo"><h4>${esc(tr("Calidad"))}</h4>${opciones("calidad", CALIDAD, o.calidad)}</div>
      <h4>${esc(tr("Por cuánto tiempo"))}</h4>
      ${opciones("tiempo", TIEMPO, o.tiempo)}
      <p class="siempre" style="margin:8px 0 0;font-size:12.5px">${esc(tr("«Siempre» lo abre al encender el PC. Lo quitas aquí o con clic en su icono junto al reloj."))}</p>
      <div class="solo-vivo rfe-cas">
        <label class="rxd-cas"><input type="checkbox" name="raton"${o.raton ? " checked" : ""}> ${esc(tr("Que se mueva con el ratón"))}</label>
        <label class="rxd-cas"><input type="checkbox" name="bateria"${o.bateria ? " checked" : ""}> ${esc(tr("Pararlo cuando el portátil esté sin cargador"))}</label>
      </div>
      <div class="rxd-bot"><button type="button" class="no">${esc(tr("Cancelar"))}</button>${puesto ? `<button type="button" class="quitar">${esc(tr("Quitar el de ahora"))}</button>` : ""}<button class="si">${esc(tr(puesto ? "Cambiarlo" : "Sí, ponerlo"))}</button></div></form>`;
    const caja = f.firstElementChild, si = f.querySelector(".si");
    const ver = () => {
      f.querySelectorAll(".solo-vivo").forEach(x => (x.hidden = caja.elements.como.value === "quieto"));
      f.querySelector(".siempre").hidden = caja.elements.tiempo.value !== "siempre";
    };
    let vivo = null;
    const cerrar = () => { clearInterval(vivo); document.removeEventListener("keydown", tecla, true); f.remove(); if (url) URL.revokeObjectURL(url); antes?.focus?.(); };
    const tecla = e => {
      if (e.key === "Escape") { e.preventDefault(); e.stopPropagation(); if (!si.disabled) cerrar(); }
      else if (e.key === "Tab") { // el foco no sale de la ventana
        const l = [...f.querySelectorAll("button,input")].filter(x => !x.disabled && x.offsetParent && (x.type !== "radio" || x.checked)), i = l.indexOf(document.activeElement);
        if (e.shiftKey ? i <= 0 : i === l.length - 1) { e.preventDefault(); l[e.shiftKey ? l.length - 1 : 0].focus(); }
      }
    };
    const ocupado = (b, t) => { f.querySelectorAll("button").forEach(x => (x.disabled = !!t)); if (t) { b.dataset.t = b.textContent; b.textContent = t; } else b.textContent = b.dataset.t; };
    caja.onchange = ver;
    f.onclick = e => { if (e.target === f && !si.disabled) cerrar(); };
    f.querySelector(".no").onclick = cerrar;
    f.querySelector(".quitar")?.addEventListener("click", async e => {
      ocupado(e.target, tr("Quitando…"));
      try { await inv("fondo_escritorio_quitar"); cerrar(); root.aviso(tr("Listo: volvió tu fondo de Windows")); }
      catch (x) { ocupado(e.target); root.aviso(tr("No pude quitarlo:") + " " + x, "var(--bad)"); }
    });
    caja.onsubmit = async e => {
      e.preventDefault();
      const d = caja.elements, q = { fondo: d.fondo.value, como: d.como.value, calidad: d.calidad.value, tiempo: d.tiempo.value, raton: d.raton.checked, bateria: d.bateria.checked };
      ocupado(si, tr("Poniéndolo…"));
      try {
        await inv("fondo_escritorio_poner", await armar(q, mio));
        const { fondo, ...resto } = q; localStorage.setItem(GUARDA, JSON.stringify(resto));
        cerrar(); root.aviso("🖥 " + tr("Fondo puesto en el escritorio. Se quita aquí o en su icono junto al reloj."));
      } catch (x) { ocupado(si); root.aviso(tr("No pude ponerlo:") + " " + x, "var(--bad)"); }
    };
    document.addEventListener("keydown", tecla, true);
    document.body.appendChild(f); ver(); si.focus({ preventScroll: true });
    f.querySelector("[name=fondo]:checked")?.closest("label").scrollIntoView({ block: "nearest" });
    if (puesto) vivo = setInterval(async () => { const e = await inv("fondo_escritorio_estado").catch(() => null); if (e && f.isConnected) f.querySelector(".gasto").textContent = gasto(e); }, 3000);
  }

  document.addEventListener("click", e => { if (e.target.closest?.("#fondoEscritorio")) abrir(); });
  root.RexFondoEscritorio = { abrir, armar };
})(window);
