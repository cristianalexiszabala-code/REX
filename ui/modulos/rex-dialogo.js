// REX · Copyright (C) 2026 CAZU · Licencia GPL-3.0-or-later (ver LICENSE).
// Diálogos propios con el estilo de REX (vidrio) en vez de confirm()/alert() del navegador.
// confirm(msg) y alert(msg) devuelven una Promesa: todo REX ya los usa con «await».
// Enter = botón principal, Esc = cancelar. RexDialogo.juegoCerrado(carpeta) solo pregunta si el juego de verdad está abierto.
(function (root) {
  "use strict";
  const css = document.createElement("style");
  css.textContent = `
.rxd-fondo{position:fixed;inset:0;z-index:99990;display:grid;place-items:center;background:rgba(6,4,12,.55);animation:rxdF .18s ease both}
.rxd-caja{width:min(460px,calc(100vw - 40px));max-height:calc(100vh - 60px);overflow:auto;padding:22px 22px 18px;border-radius:var(--radius,18px);background:var(--panel-solid,#231735);border:1px solid var(--line,rgba(255,255,255,.14));box-shadow:0 30px 80px rgba(0,0,0,.5);color:var(--text,#f3eefe);font-family:var(--font,system-ui);animation:rxdC .24s cubic-bezier(.2,.8,.2,1) both}
.rxd-caja.ancha{width:min(540px,calc(100vw - 40px))}
.rxd-caja h3{margin:0 0 8px;font-size:17px;line-height:1.3}
.rxd-caja p{margin:0 0 8px;color:var(--muted,#a99cc4);font-size:14px;line-height:1.5;white-space:pre-line}
.rxd-cas{display:flex;gap:8px;align-items:center;margin-top:12px;font-size:13.5px;color:var(--muted,#a99cc4);cursor:pointer}
.rxd-bot{display:flex;gap:10px;justify-content:flex-end;flex-wrap:wrap;margin-top:16px}
.rxd-bot button{padding:9px 16px;border-radius:var(--radius-sm,10px);border:1px solid var(--line,rgba(255,255,255,.16));background:transparent;color:inherit;font:inherit;cursor:pointer}
.rxd-bot button.si{background:var(--accent,#9b6dff);border-color:transparent;color:#fff;font-weight:600}
.rxd-bot button.si.peligro{background:var(--bad,#ff6b81)}
.rxd-bot button:focus-visible{outline:2px solid var(--accent2,#ff5fd2);outline-offset:2px}
.rxd-fuera{position:fixed;inset:0;z-index:99990;display:grid;place-items:center;background:rgba(6,4,12,.55);pointer-events:none;animation:rxdF var(--rx-t1,.15s) ease reverse both}.rxd-fuera .rxd-caja{animation:rxdC var(--rx-t1,.15s) ease reverse both}
@keyframes rxdF{from{opacity:0}}@keyframes rxdC{from{opacity:0;transform:translateY(10px) scale(.97)}}
@media (prefers-reduced-motion:reduce){.rxd-fondo,.rxd-caja{animation:none}}`;
  document.head.appendChild(css);
  const esc = s => String(s ?? "").replace(/[&<>"']/g, c => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" })[c]);
  const PELIGRO = /olvidar|borrar|quitar|descartar|forzar|controlar/i;

  // Se va con una animación corta; mientras tanto ya no recibe clics ni cuenta para el lector de pantalla.
  function irse(f) {
    if (document.documentElement.dataset.rxAnim === "no" || matchMedia("(prefers-reduced-motion: reduce)").matches) return f.remove();
    f.className = "rxd-fuera"; f.inert = true; setTimeout(() => f.remove(), 150);
  }

  // {titulo, texto, si, no (null = sin botón cancelar), peligro} → Promise<boolean>
  // Además: otro = tercer botón (devuelve "otro"), casilla = texto de una casilla (queda en o.marcada),
  // foco: "no" = empieza en el botón de cancelar y Enter suelto no acepta.
  function preguntar(o) {
    return new Promise(listo => {
      const antes = document.activeElement;
      const f = document.createElement("div");
      f.className = "rxd-fondo"; f.setAttribute("data-no-traducir", "");
      f.innerHTML = `<div class="rxd-caja${o.otro ? " ancha" : ""}" role="${o.no === null ? "alertdialog" : "dialog"}" aria-modal="true" aria-labelledby="rxdT">
        <h3 id="rxdT">${esc(o.titulo)}</h3>${o.texto ? `<p>${esc(o.texto)}</p>` : ""}
        ${o.casilla ? `<label class="rxd-cas"><input type="checkbox"> ${esc(o.casilla)}</label>` : ""}
        <div class="rxd-bot">${o.no === null ? "" : `<button class="no">${esc(o.no || "Cancelar")}</button>`}${o.otro ? `<button class="otro">${esc(o.otro)}</button>` : ""}<button class="si${o.peligro ? " peligro" : ""}">${esc(o.si || "Aceptar")}</button></div></div>`;
      const fin = v => { o.marcada = !!f.querySelector(".rxd-cas input")?.checked; document.removeEventListener("keydown", tecla, true); irse(f); antes?.focus?.(); listo(v); };
      const tecla = e => {
        if (e.key === "Escape") { e.preventDefault(); e.stopPropagation(); fin(false); }
        else if (e.key === "Enter" && e.target.tagName !== "BUTTON" && o.foco !== "no") { e.preventDefault(); fin(true); }
        else if (e.key === "Tab") { // el foco no sale del diálogo
          const b = [...f.querySelectorAll("button, input")], i = b.indexOf(document.activeElement);
          e.preventDefault(); b[(i + (e.shiftKey ? b.length - 1 : 1)) % b.length].focus();
        }
      };
      f.querySelector(".si").onclick = () => fin(true);
      const no = f.querySelector(".no"); if (no) no.onclick = () => fin(false);
      const otro = f.querySelector(".otro"); if (otro) otro.onclick = () => fin("otro");
      f.onclick = e => { if (e.target === f && o.no !== null) fin(false); };
      document.addEventListener("keydown", tecla, true);
      document.body.appendChild(f);
      f.querySelector(o.foco === "no" ? ".no" : ".si").focus();
    });
  }

  // Parte un mensaje de confirm(): la primera frase es el título y el resto la explicación.
  function partir(m) {
    m = String(m ?? "").trim();
    const p = m.split(/\n\s*\n/);
    if (p.length > 1 && p[0].length <= 140) return [p[0], p.slice(1).join("\n\n")];
    const q = m.match(/^(.{8,140}?[?!.])\s+(.+)$/s);
    return q ? [q[1], q[2]] : [m, ""];
  }
  function confirmar(m) {
    const [titulo, texto] = partir(m);
    const pregunta = /\?\s*$/.test(titulo) || /\?\s*$/.test(texto);
    return preguntar({ titulo, texto, si: pregunta ? "Sí, seguir" : "Aceptar", no: "Cancelar", peligro: PELIGRO.test(titulo) });
  }
  function avisar(m) { const [titulo, texto] = partir(m); return preguntar({ titulo, texto, si: "Entendido", no: null }).then(() => undefined); }

  // Antes de escribir en un juego: solo pregunta si de verdad está abierto. true = seguir.
  async function juegoCerrado(carpeta, o = {}) {
    const inv = root.__TAURI__ && (root.rexInvoke || root.__TAURI__.core.invoke);
    if (!inv || !carpeta) return true;
    for (let vez = 0; ; vez++) {
      let abierto = false;
      try { abierto = await inv("juego_abierto_en", { carpeta }); } catch { return true; } // si no se puede saber, no molestar
      if (!abierto) return true;
      const sigo = await preguntar({ titulo: "El juego sigue abierto", texto: vez ?  "REX todavía lo ve abierto (puede que se esté cerrando o que se haya quedado en segundo plano). Puedes esperar un momento o seguir de todos modos." : (o.texto || "Ciérralo antes de seguir: si está abierto puede pisar los cambios o bloquear los archivos."), si: vez ? "Seguir de todos modos" : (o.si || "Ya lo cerré, seguir"), no: "Cancelar" });
      if (!sigo) return false;
      if (vez || o.si) return true;
    }
  }

  root.RexDialogo = { preguntar, confirmar, avisar, juegoCerrado };
  root.confirm = confirmar;
  root.alert = avisar;
})(window);
