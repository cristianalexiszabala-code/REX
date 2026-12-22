// REX · Copyright (C) 2026 CAZU · Licencia GPL-3.0-or-later (ver LICENSE).
// «Conectar con Android»: botón en Inicio (y en Ctrl+K) que abre el panel del teléfono
// (rex-telefono.js): QR, PIN, teléfonos emparejados y jugar en el celular con Moonlight.
(() => {
  "use strict";
  const esc = s => String(s ?? "").replace(/[&<>"']/g, c => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" }[c]));
  const tr = s => (window.RexIdioma?.t ? RexIdioma.t(s) : s);
  const CSS = `
  .rxc2-capa{position:fixed;inset:0;z-index:90;display:grid;place-items:center;background:rgba(6,3,12,.55);backdrop-filter:blur(6px)}
  .rxc2{width:min(640px,94vw);max-height:88vh;overflow:auto;background:rgba(18,12,30,.95);border:1px solid rgba(255,255,255,.14);border-radius:20px;box-shadow:0 30px 90px rgba(0,0,0,.5);padding:18px 20px 22px}
  .rxc2-cab{display:flex;align-items:center;gap:12px;margin-bottom:10px}
  .rxc2-cab h2{margin:0;flex:1;font-size:20px}
  .rxc2-x{font:inherit;font-size:18px;color:inherit;background:rgba(255,255,255,.08);border:0;border-radius:10px;width:34px;height:34px;cursor:pointer}
  .rxc2 p.ayuda{margin:0 0 14px;opacity:.75;font-size:14px}`;

  function abrir() {
    if (document.getElementById("pag-celular") && window.ir) return window.ir("celular");
    if (document.querySelector(".rxc2-capa")) return;
    if (!document.getElementById("rxc2-css")) { const st = document.createElement("style"); st.id = "rxc2-css"; st.textContent = CSS; document.head.append(st); }
    const capa = document.createElement("div"); capa.className = "rxc2-capa";
    capa.innerHTML = `<div class="rxc2" role="dialog" aria-modal="true" aria-labelledby="rxc2-t">
      <div class="rxc2-cab"><h2 id="rxc2-t">📱 ${esc(tr("Conectar con Android"))}</h2><button class="rxc2-x" aria-label="${esc(tr("Cerrar"))}">✕</button></div>
      <p class="ayuda">${esc(tr("Enciende el puente y escanea el QR con el teléfono (los dos en el mismo Wi-Fi). Desde el celular puedes ver tu biblioteca, usar los cheats y jugar los juegos del PC con Moonlight."))}</p>
      <div class="rxc2-panel"></div></div>`;
    const cerrar = () => { capa.remove(); document.removeEventListener("keydown", tecla); };
    const tecla = e => { if (e.key === "Escape") cerrar(); };
    capa.addEventListener("click", e => { if (e.target === capa) cerrar(); });
    capa.querySelector(".rxc2-x").onclick = cerrar;
    document.addEventListener("keydown", tecla);
    document.body.append(capa);
    const panel = capa.querySelector(".rxc2-panel");
    if (window.RexTelefono?.montar) RexTelefono.montar(panel);
    else panel.textContent = tr("Esta función no está disponible en esta copia de REX.");
  }

  function conectar() {
    const bot = document.querySelector("#pag-inicio .heroe .botones");
    if (bot && !document.getElementById("btnAndroid")) {
      const b = document.createElement("button"); b.className = "boton sec"; b.id = "btnAndroid"; b.type = "button";
      b.textContent = "📱 " + tr("Conectar con Android"); b.onclick = abrir; bot.append(b);
    }
    // Inicio del diseño nuevo (rex-pantallas): se vuelve a pintar, así que se vigila.
    const ini = document.getElementById("rexInicio");
    const poner = () => {
      const cab = ini?.querySelector("header.rxi-cab");
      if (cab && !cab.querySelector(".rxc2-ini")) {
        const b = document.createElement("button"); b.type = "button"; b.className = "rxi-b rxc2-ini";
        b.style.marginLeft = "auto"; b.textContent = "📱 " + tr("Conectar con Android"); b.onclick = abrir; cab.append(b);
      }
    };
    if (ini) { new MutationObserver(poner).observe(ini, { childList: true, subtree: true }); poner(); }
    try { if (typeof COMANDOS !== "undefined" && Array.isArray(COMANDOS)) COMANDOS.push(["Conectar con Android (QR y jugar en el celular)", abrir]); } catch (_) {}
  }

  window.RexConectar = { abrir, conectar };
  if (document.readyState === "loading") document.addEventListener("DOMContentLoaded", conectar); else setTimeout(conectar, 0);
})();
