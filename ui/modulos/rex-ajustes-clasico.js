/*! REX · ajustes extra del diseño clásico (v1.0)
 *  Añade tarjetas a la página Ajustes. Todo se guarda en PREF (localStorage «rex-pref»)
 *  y se aplica al momento. No quita nada de lo que ya había.
 */
(function () {
  "use strict";
  const $ = s => document.querySelector(s), $$ = s => [...document.querySelectorAll(s)];
  // PREF y guardarPref son «const» de app.js: se leen por su nombre, no por window.
  const P = typeof PREF !== "undefined" ? PREF : null, guardar = typeof guardarPref !== "undefined" ? guardarPref : null;
  if (!P || !guardar) return;

  const DEF = {
    texto: 100, esquinas: 16, opacidad: 100, densidad: "normal", acento: "", lateral: "normal",
    contraste: false, movimiento: "sistema", fuente: "sistema", cursorGrande: false,
    portadas: "mediana", verTiempo: true, ordenInicial: "reciente",
    paginaInicio: "inicio", reloj: true, minimizarJugar: false,
    avisosSeg: 3.2, avisosPos: "abajo-der", avisosSonido: true,
    trIdioma: "es", trProveedor: "ollama", trLote: 40,
    cheatsRecordar: true, cheatsConfirmar: true,
  };
  for (const k in DEF) if (!(k in P)) P[k] = DEF[k];

  /* ---------- aplicar ---------- */
  function aplicar() {
    const r = document.documentElement.style, b = document.body;
    r.setProperty("--escala-texto", P.texto / 100);
    document.documentElement.style.fontSize = P.texto + "%";
    r.setProperty("--radius", P.esquinas + "px");
    r.setProperty("--opacidad-panel", P.opacidad / 100);
    if (P.acento) r.setProperty("--accent", P.acento); else r.removeProperty("--accent");
    b.classList.toggle("densa", P.densidad === "compacta");
    b.classList.toggle("amplia", P.densidad === "amplia");
    b.classList.toggle("lateral-mini", P.lateral === "mini");
    b.classList.toggle("alto-contraste", !!P.contraste);
    b.classList.toggle("cursor-grande", !!P.cursorGrande);
    b.classList.toggle("sin-anim", P.movimiento === "nada" || !P.anim || (P.movimiento === "sistema" && matchMedia("(prefers-reduced-motion: reduce)").matches));
    b.dataset.fuente = P.fuente;
    b.dataset.portadas = P.portadas;
    b.classList.toggle("sin-tiempo", !P.verTiempo);
    b.classList.toggle("sin-reloj", !P.reloj);
    b.dataset.avisos = P.avisosPos;
  }

  /* ---------- avisos: duración, posición y sonido ---------- */
  const avisoViejo = window.aviso;
  window.aviso = function (texto, color) {
    const a = document.createElement("div");
    a.className = "aviso"; a.textContent = texto;
    if (color) a.style.borderLeftColor = color;
    $("#avisos")?.append(a);
    if (P.avisosSonido && window.RexSonidos?.activo) try { RexSonidos.tocar?.("aviso"); } catch (e) {}
    setTimeout(() => { a.classList.add("sale"); setTimeout(() => a.remove(), 300); }, P.avisosSeg * 1000);
  };
  if (!avisoViejo) window.aviso = window.aviso;

  /* ---------- minimizar REX al jugar ---------- */
  const jugarViejo = window.jugar;
  if (jugarViejo) window.jugar = async (...a) => {
    const r = await jugarViejo(...a);
    if (P.minimizarJugar) try { await window.__TAURI__?.window?.getCurrentWindow?.().minimize(); } catch (e) {}
    return r;
  };

  /* ---------- orden inicial de la biblioteca ---------- */
  try { if (typeof orden !== "undefined") { orden = P.ordenInicial; $$("#bibOrden button").forEach(x => x.classList.toggle("activo", x.dataset.o === orden)); } } catch (e) {}

  /* ---------- tarjetas ---------- */
  const fila = (txt, ayuda, control) => `<div class="aj-fila"><div><b>${txt}</b>${ayuda ? `<small>${ayuda}</small>` : ""}</div><div class="aj-ctl">${control}</div></div>`;
  const rango = (k, min, max, paso, suf) => `<input type="range" data-k="${k}" min="${min}" max="${max}" step="${paso}" value="${P[k]}"><output data-o="${k}">${P[k]}${suf}</output>`;
  const sel = (k, ops) => `<select data-k="${k}">${ops.map(([v, t]) => `<option value="${v}"${String(P[k]) === v ? " selected" : ""}>${t}</option>`).join("")}</select>`;
  const sw = k => `<div class="switch${P[k] ? " on" : ""}" data-sw="${k}" role="switch" tabindex="0"></div>`;
  const SUF = { texto: " %", esquinas: " px", opacidad: " %", avisosSeg: " s", trLote: "" };

  const html = `
  <div class="tarjeta aj-extra" style="margin-bottom:18px"><h2>🎨 Apariencia avanzada</h2>
    ${fila("Tamaño del texto", "Agranda o achica toda la interfaz", rango("texto", 85, 130, 5, " %"))}
    ${fila("Esquinas", "Qué tan redondeadas se ven las tarjetas", rango("esquinas", 0, 28, 2, " px"))}
    ${fila("Opacidad de los paneles", "Menos = se ve más el fondo animado", rango("opacidad", 40, 100, 5, " %"))}
    ${fila("Color de acento", "Vacío = el del estilo", `<input type="color" data-k="acento" value="${P.acento || "#b18cff"}"><button class="boton sec mini" id="ajAcentoQuitar">↺</button>`)}
    ${fila("Densidad", "Espacio entre elementos", sel("densidad", [["compacta", "Compacta"], ["normal", "Normal"], ["amplia", "Amplia"]]))}
    ${fila("Letra", "", sel("fuente", [["sistema", "Segoe UI (Windows)"], ["redonda", "Redondeada"], ["mono", "Monoespaciada"], ["pixel", "Pixel (retro)"]]))}
    ${fila("Animaciones", "", sel("movimiento", [["sistema", "Como Windows"], ["todas", "Todas"], ["nada", "Ninguna"]]))}
    ${fila("Alto contraste", "Texto y bordes más marcados", sw("contraste"))}
    ${fila("Cursor grande", "", sw("cursorGrande"))}
  </div>
  <div class="tarjeta aj-extra" style="margin-bottom:18px"><h2>🎮 Biblioteca y juegos</h2>
    ${fila("Tamaño de las portadas", "", sel("portadas", [["pequena", "Pequeñas"], ["mediana", "Medianas"], ["grande", "Grandes"]]))}
    ${fila("Orden al abrir", "", sel("ordenInicial", [["reciente", "Recientes"], ["nombre", "A–Z"], ["tiempo", "Más jugados"]]))}
    ${fila("Mostrar tiempo jugado", "", sw("verTiempo"))}
    ${fila("Minimizar REX al jugar", "Deja más memoria y pantalla al juego", sw("minimizarJugar"))}
  </div>
  <div class="tarjeta aj-extra" style="margin-bottom:18px"><h2>🌐 Traducción</h2>
    ${fila("Traducir al", "Idioma destino por defecto", sel("trIdioma", [["es", "Español"], ["en", "Inglés"], ["pt", "Portugués"], ["fr", "Francés"], ["it", "Italiano"], ["de", "Alemán"]]))}
    ${fila("Servicio por defecto", "", sel("trProveedor", [["ollama", "Ollama (local)"], ["gemini", "Gemini"], ["groq", "Groq"], ["azure", "Azure"], ["deepl", "DeepL"], ["mistral", "Mistral"], ["cerebras", "Cerebras"], ["openrouter", "OpenRouter"], ["local", "Sin IA"]]))}
    ${fila("Líneas por lote", "Más = más rápido, pero la IA se equivoca más", rango("trLote", 10, 120, 10, ""))}
  </div>
  <div class="tarjeta aj-extra" style="margin-bottom:18px"><h2>🛠 Cheats y guardados</h2>
    ${fila("Recordar la última carpeta de guardados", "", sw("cheatsRecordar"))}
    ${fila("Pedir confirmación antes de guardar cambios", "REX siempre hace copia (.bak) antes", sw("cheatsConfirmar"))}
  </div>
  <div class="tarjeta aj-extra" style="margin-bottom:18px"><h2>🔔 Inicio y avisos</h2>
    ${fila("Al abrir REX, ir a", "", sel("paginaInicio", [["inicio", "Inicio"], ["biblioteca", "Biblioteca"], ["ultima", "Donde lo dejé"]]))}
    ${fila("Mostrar reloj en Inicio", "", sw("reloj"))}
    ${fila("Duración de los avisos", "", rango("avisosSeg", 2, 10, 0.5, " s"))}
    ${fila("Posición de los avisos", "", sel("avisosPos", [["abajo-der", "Abajo a la derecha"], ["abajo-izq", "Abajo a la izquierda"], ["arriba-der", "Arriba a la derecha"]]))}
    ${fila("Sonido en los avisos", "", sw("avisosSonido"))}
  </div>
  <div class="tarjeta aj-extra" style="margin-bottom:18px"><h2>💾 Tus ajustes</h2>
    <div class="botones" style="flex-wrap:wrap;gap:8px">
      <button class="boton sec" id="ajExportar">⬇ Exportar ajustes</button>
      <button class="boton sec" id="ajImportar">⬆ Importar ajustes</button>
      <button class="boton sec" id="ajRestablecer">↺ Restablecer estos ajustes</button>
    </div>
    <p class="ayuda" style="margin-top:8px">El archivo no lleva claves de servicios: esas solo viven en la memoria mientras REX está abierto.</p>
  </div>`;

  function montar() {
    const pag = $("#pag-ajustes"); if (!pag || pag.querySelector(".aj-extra")) return;
    pag.insertAdjacentHTML("beforeend", html);
    pag.querySelectorAll("[data-k]").forEach(el => el.addEventListener("input", () => {
      const k = el.dataset.k, v = el.type === "range" ? +el.value : el.value;
      P[k] = v; guardar(); aplicar();
      const o = pag.querySelector(`[data-o="${k}"]`); if (o) o.textContent = v + (SUF[k] || "");
      if (k === "ordenInicial") try { orden = v; window.pintarBiblioteca?.(); } catch (e) {}
    }));
    pag.querySelectorAll("[data-sw]").forEach(el => {
      const t = () => { P[el.dataset.sw] = !P[el.dataset.sw]; el.classList.toggle("on", P[el.dataset.sw]); guardar(); aplicar(); };
      el.onclick = t; el.onkeydown = e => (e.key === " " || e.key === "Enter") && (e.preventDefault(), t());
    });
    $("#ajAcentoQuitar").onclick = () => { P.acento = ""; guardar(); aplicar(); };
    $("#ajExportar").onclick = () => {
      const a = document.createElement("a");
      a.href = URL.createObjectURL(new Blob([JSON.stringify({ rex: "ajustes-clasico", version: 1, valores: P }, null, 2)], { type: "application/json" }));
      a.download = "rex-ajustes.json"; a.click();
    };
    $("#ajImportar").onclick = () => {
      const i = document.createElement("input"); i.type = "file"; i.accept = ".json";
      i.onchange = async () => { try { const d = JSON.parse(await i.files[0].text()); if (d.rex !== "ajustes-clasico") throw 0; Object.assign(P, d.valores); guardar(); location.reload(); } catch (e) { window.aviso("Ese archivo no es de ajustes de REX"); } };
      i.click();
    };
    $("#ajRestablecer").onclick = async () => { if (await confirm("¿Volver estos ajustes a como venían?")) { Object.assign(P, DEF); guardar(); location.reload(); } };
  }

  aplicar(); montar();
  // Página al abrir REX (solo la primera vez en la sesión: al recargar manda «donde lo dejé»).
  if (!sessionStorage.getItem("rex-pagina") && P.paginaInicio === "biblioteca") sessionStorage.setItem("rex-pagina", "biblioteca");
  if (P.paginaInicio === "ultima" && !sessionStorage.getItem("rex-pagina") && localStorage.getItem("rex-ultima-pagina")) sessionStorage.setItem("rex-pagina", localStorage.getItem("rex-ultima-pagina"));
  addEventListener("beforeunload", () => { const p = sessionStorage.getItem("rex-pagina"); if (p) localStorage.setItem("rex-ultima-pagina", p); });
  window.RexAjustesClasico = { aplicar, DEF };
})();
