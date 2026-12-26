// REX · Copyright (C) 2026 CAZU · Licencia GPL-3.0-or-later (ver LICENSE).
// Tarjeta del PC mientras el celular manda o se lleva un juego. El avance lo cuenta el celular
// (inter_pase → «puente-pase»); el dibujo es rex-pase.js. No abre ni trae al frente la ventana.
(() => {
  "use strict";
  const T = window.__TAURI__;
  if (!T?.event || !window.RexPase) return;
  const CSS = `
#rxpc{position:fixed;right:24px;bottom:24px;z-index:49;width:340px;max-width:calc(100vw - 48px);padding:14px;display:grid;gap:8px;text-align:center;background:var(--panel-solid);border:1px solid var(--line);border-radius:var(--radius);box-shadow:0 12px 30px rgba(0,0,0,.35)}
#rxpc .txt{margin:0;padding:0 22px;font-weight:700;overflow-wrap:anywhere}
#rxpc small{color:var(--muted)}
#rxpc .x{position:absolute;top:6px;right:6px;width:28px;height:28px;border:0;border-radius:8px;background:none;color:var(--muted);cursor:pointer}
#rxpc .x:hover{background:var(--line);color:var(--text)}
body.con-pase-pc:not([data-avisos="arriba-der"]):not([data-avisos="abajo-izq"]) #avisos{bottom:calc(var(--rxpc-alto) + 36px)}`;
  const mb = b => b > 1e9 ? (b / 1e9).toFixed(1) + " GB" : b > 1e6 ? Math.round(b / 1e6) + " MB" : Math.max(1, Math.round(b / 1e3)) + " KB";
  let caja = null, dibujo = null, son = null, id = null, oculto = null, ultimo = null;
  const acabados = new Set(); // un «pasando» atrasado no revive lo que ya terminó
  let relojes = [];
  const limpiar = () => { relojes.forEach(clearTimeout); relojes = []; };
  const luego = (ms, f) => relojes.push(setTimeout(f, ms));

  function quitar() {
    dibujo?.quitar(); caja?.remove(); caja = dibujo = null;
    document.body.classList.remove("con-pase-pc");
  }
  function crear() {
    if (!document.getElementById("rxpc-css")) {
      const s = document.createElement("style"); s.id = "rxpc-css"; s.textContent = CSS; document.head.append(s);
    }
    caja = document.createElement("section"); caja.id = "rxpc";
    caja.setAttribute("aria-label", "Envío con el celular");
    // El lector anuncia la frase (role=status), no cada porcentaje.
    caja.innerHTML = `<button class="x" title="Ocultar" aria-label="Ocultar">✕</button><div class="d"></div><p class="txt" role="status"><span></span> <span data-no-traducir></span></p><small></small>`;
    caja.querySelector(".x").onclick = () => { oculto = id; quitar(); };
    document.body.append(caja);
    dibujo = window.RexPase.montar(caja.querySelector(".d"));
    document.body.classList.add("con-pase-pc");
  }
  // Solo se escribe si cambió: así el lector no repite lo mismo.
  const poner = (el, t) => { if (el.textContent !== t) el.textContent = t; };
  function frase(t, nombre) {
    const [a, b] = caja.querySelectorAll(".txt span");
    poner(a, t); poner(b, nombre);
    document.body.style.setProperty("--rxpc-alto", caja.offsetHeight + "px");
  }

  function llega(d) {
    if (acabados.has(d.id) && d.fase === "pasando") return;
    limpiar();
    if (id !== d.id) son = window.RexPase.sonidos(d.sentido === "al-pc");
    id = d.id; ultimo = d;
    const fin = d.fase !== "pasando";
    if (fin) acabados.add(d.id);
    if (oculto === d.id) return;
    if (!caja) crear();
    const p = d.total ? d.hechos / d.total : 0, nombre = `«${d.nombre}»`;
    dibujo.poner({ sentido: d.sentido, fase: d.fase, p }); son({ fase: d.fase, p });
    caja.querySelector("small").textContent = d.fase === "error" ? "" : d.fase === "listo" ? `✓ ${mb(d.total)}`
      : d.hechos >= d.total ? "Terminando de guardar…" : `${mb(d.hechos)} / ${mb(d.total)} · ${Math.floor(p * 100)}%`;
    if (d.fase === "error") frase("Se detuvo. Pídelo otra vez en el celular: sigue donde quedó.", "");
    else if (d.fase === "listo") frase(d.sentido === "al-pc" ? "✓ Ya está en el PC:" : "✓ Ya está en tu celular:", nombre);
    else frase(d.sentido === "al-pc" ? "📱 Tu celular te está enviando" : "📲 Enviando a tu celular", nombre);
    if (fin) return luego(d.fase === "listo" ? 4000 : 8000, quitar);
    luego(15000, () => { if (caja) { dibujo.poner({ sentido: d.sentido, fase: "espera", p }); caja.querySelector("small").textContent = "Esperando al celular…"; } });
    luego(70000, quitar);
  }
  T.event.listen("puente-pase", e => llega(e.payload));
})();
