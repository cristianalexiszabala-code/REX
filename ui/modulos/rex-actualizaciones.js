// REX · Copyright (C) 2026 CAZU · Licencia GPL-3.0-or-later (ver LICENSE).
// Pestaña «Actualizaciones»: las versiones publicadas en GitHub y lo que trae cada una.
// Botón en el menú lateral (antes de Ajustes) y comando en Ctrl+K.
// Actualizar solo cambia el programa: perfiles, ajustes, biblioteca y partidas viven en
// %APPDATA%\com.cazu.rex y en las carpetas de los juegos, y no se tocan.
(() => {
  "use strict";
  const T = window.__TAURI__;
  const inv = (c, a) => (window.rexInvoke || T?.core?.invoke || (() => Promise.reject("Modo demostración: abre REX con «npm run dev».")))(c, a);
  const esc = s => String(s ?? "").replace(/[&<>"']/g, c => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" }[c]));
  // Markdown sencillo de GitHub: **negrita**, `código` y títulos; todo se escapa antes.
  const md = t => esc(t).replace(/\*\*(.+?)\*\*/g, "<b>$1</b>").replace(/`([^`\n]+)`/g, "<code>$1</code>").replace(/^#{1,4}\s*(.+)$/gm, "<b>$1</b>").replace(/^```\w*$/gm, "");
  const tr = s => (window.RexIdioma?.t ? RexIdioma.t(s) : s);

  const CSS = `
  .rxa-capa{position:fixed;inset:0;z-index:90;display:grid;place-items:center;background:rgba(6,3,12,.55);backdrop-filter:blur(6px);animation:rxaF .2s ease}
  .rxa{width:min(720px,94vw);max-height:86vh;display:flex;flex-direction:column;background:rgba(18,12,30,.94);border:1px solid rgba(255,255,255,.14);border-radius:20px;box-shadow:0 30px 90px rgba(0,0,0,.5);overflow:hidden}
  .rxa-cab{display:flex;align-items:center;gap:12px;padding:18px 20px;border-bottom:1px solid rgba(255,255,255,.08)}
  .rxa-cab h2{margin:0;font-size:20px;flex:1}
  .rxa-x{font:inherit;font-size:18px;color:inherit;background:rgba(255,255,255,.08);border:0;border-radius:10px;width:34px;height:34px;cursor:pointer}
  .rxa-cuerpo{overflow:auto;padding:14px 20px 20px;display:grid;gap:12px}
  .rxa-nota{font-size:13px;opacity:.75}
  .rxa-v{padding:14px 16px;border-radius:14px;background:rgba(255,255,255,.05);border:1px solid rgba(255,255,255,.08)}
  .rxa-v.nueva{border-color:var(--acento,#9b6dff);background:color-mix(in srgb,var(--acento,#9b6dff) 12%,transparent)}
  .rxa-v h3{margin:0 0 4px;font-size:16px;display:flex;gap:8px;align-items:center;flex-wrap:wrap}
  .rxa-pill{font-size:11px;font-weight:600;padding:2px 8px;border-radius:99px;background:rgba(255,255,255,.12)}
  .rxa-pill.ok{background:rgba(52,211,153,.2)} .rxa-pill.new{background:rgba(155,109,255,.3)}
  .rxa-v pre{white-space:pre-wrap;font:inherit;font-size:14px;line-height:1.45;margin:8px 0 0;opacity:.9}
  .rxa-v small{opacity:.6}
  .rxa-bot{display:flex;gap:8px;flex-wrap:wrap;margin-top:10px}
  @keyframes rxaF{from{opacity:0}}
  @media (prefers-reduced-motion:reduce){.rxa-capa{animation:none}}`;

  function fecha(s) { try { return s ? new Date(s).toLocaleDateString(undefined, { day: "numeric", month: "long", year: "numeric" }) : ""; } catch (_) { return ""; } }

  async function abrir() {
    if (document.querySelector(".rxa-capa")) return;
    if (!document.getElementById("rxa-css")) { const st = document.createElement("style"); st.id = "rxa-css"; st.textContent = CSS; document.head.append(st); }
    const capa = document.createElement("div"); capa.className = "rxa-capa";
    capa.innerHTML = `<div class="rxa" role="dialog" aria-modal="true" aria-labelledby="rxa-t">
      <div class="rxa-cab"><h2 id="rxa-t">🆕 ${esc(tr("Actualizaciones"))}</h2><button class="rxa-x" aria-label="${esc(tr("Cerrar"))}">✕</button></div>
      <div class="rxa-cuerpo"><p class="rxa-nota">${esc(tr("Actualizar solo cambia el programa. Tus perfiles, ajustes, biblioteca y partidas se quedan como están."))}</p><div class="rxa-lista">…</div></div></div>`;
    const cerrar = () => { capa.remove(); document.removeEventListener("keydown", tecla); };
    const tecla = e => { if (e.key === "Escape") cerrar(); };
    capa.addEventListener("click", e => { if (e.target === capa) cerrar(); });
    capa.querySelector(".rxa-x").onclick = cerrar;
    document.addEventListener("keydown", tecla);
    document.body.append(capa);
    const lista = capa.querySelector(".rxa-lista");
    try {
      const r = await inv("actualizacion_lista");
      if (r.estado === "apagado") { lista.innerHTML = `<p>${esc(tr("Las actualizaciones están apagadas en esta copia de REX."))}</p>`; return; }
      if (!r.versiones.length) { lista.innerHTML = `<p>${esc(tr("Todavía no hay versiones publicadas."))} ${esc(tr("Tienes la"))} ${esc(r.actual)}.</p>`; return; }
      lista.innerHTML = r.versiones.map(v => `<div class="rxa-v${v.mas_nueva ? " nueva" : ""}">
        <h3>REX ${esc(v.version)} ${v.es_actual ? `<span class="rxa-pill ok">${esc(tr("La que tienes"))}</span>` : ""}${v.mas_nueva ? `<span class="rxa-pill new">${esc(tr("Nueva"))}</span>` : ""}${v.prueba ? `<span class="rxa-pill">${esc(tr("De prueba"))}</span>` : ""}</h3>
        <small>${esc(fecha(v.fecha))}${v.titulo && v.titulo !== "v" + v.version ? " · " + esc(v.titulo) : ""}</small>
        ${v.notas ? `<pre>${md(v.notas)}</pre>` : ""}
        <div class="rxa-bot">${v.url ? `<button class="boton sec mini2" data-ver="${esc(v.version)}">${esc(tr("Ver en GitHub"))}</button>` : ""}${v.mas_nueva ? `<button class="boton mini2" data-buscar>${esc(tr("Actualizar a esta"))}</button>` : ""}</div>
      </div>`).join("");
      lista.querySelectorAll("[data-ver]").forEach(b => b.onclick = () => inv("actualizacion_pagina", { version: b.dataset.ver }).catch(e => window.aviso?.(String(e))));
      lista.querySelectorAll("[data-buscar]").forEach(b => b.onclick = async () => {
        localStorage.removeItem("rex-act-dia"); cerrar();
        const r = window.RexActualizar?.revisar ? await RexActualizar.revisar({ forzar: true }) : null; if (!r || r.estado !== "nueva") await inv("actualizacion_pagina");
      });
    } catch (e) {
      lista.innerHTML = `<p style="color:#fca5a5">${esc(tr("No pude consultar GitHub. Revisa tu internet."))}<br><small>${esc(e)}</small></p>`;
    }
  }

  function conectar() {
    const aj = document.querySelector('#menu .nav-item[data-pag="ajustes"]');
    if (aj && !document.getElementById("navActualizaciones")) {
      const b = document.createElement("button"); b.className = "nav-item"; b.id = "navActualizaciones"; b.type = "button";
      b.innerHTML = `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M21 12a9 9 0 1 1-3-6.7L21 8"/><path d="M21 3v5h-5"/><path d="M12 8v5l3 2"/></svg>${esc(tr("Actualizaciones"))}`;
      b.onclick = abrir; aj.before(b);
    }
    try { if (typeof COMANDOS !== "undefined" && Array.isArray(COMANDOS)) COMANDOS.push(["Actualizaciones: ver qué trae cada versión", abrir]); } catch (_) {}
  }

  window.RexActualizaciones = { abrir, conectar };
  if (document.readyState === "loading") document.addEventListener("DOMContentLoaded", conectar); else setTimeout(conectar, 0);
})();
