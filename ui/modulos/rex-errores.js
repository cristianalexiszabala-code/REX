// REX · Copyright (C) 2026 CAZU · Licencia GPL-3.0-or-later (ver LICENSE).
// Errores que se entienden: a los avisos rojos les suma qué puedes hacer, un botón para
// reintentar lo último que pulsaste. El de «¿Algo no funciona?» (informe) lo pone rex-ayuda.js.
// Se carga antes de integracion.js, que envuelve este window.aviso con «No molestar».
(function (root) {
  "use strict";
  // [patrón, qué hacer, ¿sirve reintentar?]. Gana el primero que coincida.
  const AYUDAS = [
    [/os error (32|33)\b|being used by another process|est[aá] siendo utilizado|sigue abierto/i, "Otro programa tiene ese archivo abierto. Cierra el juego y vuelve a intentar.", 1],
    [/os error (112|28|39)\b|no space left|espacio (suficiente )?en (el )?disco/i, "No queda espacio en el disco. Libera un poco y vuelve a intentar.", 1],
    [/os error (5|13)\b|access is denied|acceso denegado|permission denied/i, "Windows no deja escribir ahí. Cierra el juego y mira si el antivirus lo bloqueó. Si está en «Archivos de programa», muévelo a otra carpeta.", 1],
    [/os error [23]\b|no such file|cannot find the (file|path)|no se (puede )?encontr/i, "Ese archivo o carpeta ya no está. Si moviste el juego, vuelve a agregarlo desde su carpeta nueva.", 0],
    [/\b429\b|rate.?limit|too many requests|quota|cuota/i, "El servicio pide esperar porque recibió muchas peticiones. Prueba en unos minutos o elige otro traductor.", 1],
    [/\b40[13]\b|unauthori[sz]ed|forbidden|invalid.{0,12}key|clave.{0,20}(inv[aá]lida|incorrecta|no sirve)/i, "El servicio no aceptó tu clave. Revísala en Traducir.", 0],
    [/ollama|11434/i, "Abre Ollama y espera unos segundos antes de reintentar.", 1],
    [/timed? ?out|tard[oó] demasiado|tiempo de espera/i, "Tardó demasiado en responder. Revisa tu internet y vuelve a intentar.", 1],
    [/error sending request|dns|connection|conexi[oó]n|sin internet|network|descarga se cort[oó]|No pude consultar GitHub/i, "Parece un problema de internet. Revisa la conexión y vuelve a intentar.", 1],
    [/da[ñn]ado|JSON|corrupt/i, "El archivo está dañado o incompleto. Si REX hizo una copia, puedes volver a ella desde Historial.", 0],
    [/fallo interno|panick/i, "Es un fallo de REX, no tuyo. Con el informe se puede arreglar.", 0],
  ];
  const explicar = t => { const a = AYUDAS.find(([r]) => r.test(t)); return a ? { hacer: a[1], reintentar: !!a[2] } : null; };

  // Lo último que se pulsó, para «Reintentar». Lo que borra o cierra nunca se repite solo.
  let ultimo = null;
  document.addEventListener("click", e => {
    const b = e.target.closest?.("button,[role=button]");
    if (!b || b.closest("#avisos,.nav-item,.rxd-fondo")) return;
    ultimo = /borrar|quitar|eliminar|olvidar|restablecer|cerrar|desinstalar/i.test(b.textContent + (b.title || "")) ? null : { b, t: Date.now() };
  }, true);

  const st = document.createElement("style"); st.textContent = `
#avisos .aviso.rxe{max-width:min(440px,calc(100vw - 48px));flex-wrap:wrap;gap:8px 10px}
.rxe small{flex:0 0 100%;opacity:.8;line-height:1.4}
.rxe-b{display:flex;gap:8px}
.rxe-b button{font:inherit;font-size:12.5px;padding:5px 12px;border-radius:99px;cursor:pointer;color:inherit;background:none;border:1px solid var(--line,rgba(255,255,255,.2))}
.rxe-b button:first-child{background:var(--accent,#9b6dff);color:var(--on-accent,#fff);border-color:transparent}`;
  document.head.append(st);

  const base = root.aviso;
  root.aviso = (texto, color) => {
    base(texto, color);
    if (!/--bad/.test(color || "")) return;
    const puesto = document.querySelector("#avisos")?.lastElementChild; if (!puesto?.classList.contains("aviso")) return;
    const x = explicar(String(texto)), u = ultimo && Date.now() - ultimo.t < 120000 ? ultimo.b : null, bs = [];
    const boton = (t, f) => { const b = document.createElement("button"); b.textContent = t; b.onclick = e => { e.stopPropagation(); b.closest(".aviso").remove(); f(); }; bs.push(b); };
    if (x?.reintentar && u?.isConnected && !u.disabled) boton("Reintentar", () => { if (u.isConnected) u.click(); });
    if (!x) return; // lo que no se reconoce queda como estaba
    const a = puesto.cloneNode(true); puesto.replaceWith(a); // el original se borra solo a los pocos segundos
    a.classList.add("rxe"); a.setAttribute("role", "alert");
    if (x) { const s = document.createElement("small"); s.textContent = x.hacer; a.append(s); }
    if (bs.length) { const d = document.createElement("div"); d.className = "rxe-b"; d.append(...bs); a.append(d); }
    // Con botones hace falta más tiempo: se queda mientras tenga el cursor o el foco encima.
    const irse = () => { if (a.matches(":hover,:focus-within")) return setTimeout(irse, 1500); a.classList.add("sale"); setTimeout(() => a.remove(), 300); };
    setTimeout(irse, Math.max(9, +root.RexAjustes?.v?.["not.duracion"] || 0) * 1000);
  };
  root.RexErrores = { explicar };
})(window);
