/*! REX · puente entre Ajustes (rex-ajustes.js) y las preferencias de la app (PREF, «rex-pref»).
 *  Ajustes manda: aPref(v) copia sus valores a PREF y los aplica. migrar(v) trae, una vez, lo que se guardaba
 *  en la pantalla vieja de Ajustes. La foto de esos valores viejos queda en PREF.viejo.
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
  if (!P.viejo) { P.viejo = {}; for (const k of [...Object.keys(DEF), "anim", "fondoCal", "fondoFps", "escena"]) if (k in P) P.viejo[k] = P[k]; guardar(); }
  for (const k in DEF) if (!(k in P)) P[k] = DEF[k];

  /* ---------- aplicar ---------- */
  function aplicar() {
    const r = document.documentElement.style, b = document.body;
    r.setProperty("--escala-texto", P.texto / 100);
    document.documentElement.style.fontSize = P.texto + "%";
    r.setProperty("--opacidad-panel", P.opacidad / 100);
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

  /* ---------- Ajustes → PREF ---------- */
  function aPref(v) {
    const si = (k, x) => (v[k] === undefined ? P[x] : v[k]), anim = P.anim;
    const t = +si("ui.transparencia", "opacidad");
    Object.assign(P, {
      texto: +si("ui.texto", "texto"), contraste: !!v["ui.contraste"], densidad: si("ui.densidad", "densidad"),
      opacidad: t <= 45 ? 100 : Math.round(100 - (t - 45) / 45 * 60),
      fuente: v["ui.fuente"] === "redondeada" ? "redonda" : v["ui.fuente"] || "sistema",
      movimiento: { si: "nada", no: "todas" }[v["anim.reducir"]] || "sistema", anim: v["anim.activas"] !== false,
      cursorGrande: v["acc.cursor"] === "grande", portadas: "mediana", // el tamaño lo pone «--rx-portada»
      verTiempo: v["jg.verTiempo"] !== false, ordenInicial: si("jg.orden", "ordenInicial"), minimizarJugar: !!v["jg.minimizar"], reloj: v["ini.reloj"] !== false,
      paginaInicio: { biblioteca: "biblioteca", donde: "ultima" }[v["ini.abrirEn"]] || "inicio",
      avisosSeg: +si("not.duracion", "avisosSeg"), avisosPos: { sd: "arriba-der", ic: "abajo-centro", ii: "abajo-izq" }[v["not.posicion"]] || "abajo-der",
      avisosSonido: v["not.sonido"] !== false, cheatsConfirmar: v["ch.confirmar"] !== false,
      fondoCal: si("rend.calidad", "fondoCal"), fondoFps: +si("rend.fps", "fondoFps"),
    });
    guardar();
    if (anim !== P.anim) window.aplicarPref?.();
    aplicar();
  }

  /* ---------- de la pantalla vieja a Ajustes ---------- */
  // Sin «archivo»: una vez por perfil, y solo donde Ajustes sigue de fábrica. Con «archivo» (importar uno viejo): manda el archivo.
  function migrar(v, archivo) {
    const o = archivo || P.viejo || {};
    if (!archivo) { if (v._mig) return; v._mig = 1; }
    const D = window.RexAjustes.DEF;
    const pon = (k, x) => { if (x !== undefined && (archivo || String(v[k]) === String(D[k]))) v[k] = x; };
    const si = (k, f) => { if (o[k] !== undefined && o[k] !== DEF[k]) f(o[k]); };
    const tope = (x, a, b) => Math.min(b, Math.max(a, x));
    si("texto", x => pon("ui.texto", +x)); si("contraste", x => pon("ui.contraste", !!x)); si("densidad", x => pon("ui.densidad", x));
    si("esquinas", x => pon("ui.esquinas", tope(Math.round(x / 1.6) * 10, 0, 160)));
    si("opacidad", x => pon("ui.transparencia", tope(Math.round((45 + (100 - x) / 60 * 45) / 5) * 5, 0, 90)));
    si("fuente", x => pon("ui.fuente", x === "redonda" ? "redondeada" : x));
    si("movimiento", x => pon("anim.reducir", { nada: "si", todas: "no" }[x]));
    if (o.anim === false) pon("anim.activas", false);
    si("cursorGrande", x => x && pon("acc.cursor", "grande"));
    si("portadas", x => pon("jg.tamano", { pequena: 80, grande: 130 }[x]));
    si("ordenInicial", x => pon("jg.orden", x));
    si("paginaInicio", x => pon("ini.abrirEn", { biblioteca: "biblioteca", ultima: "donde" }[x]));
    si("avisosSeg", x => pon("not.duracion", tope(Math.round(x), 2, 15)));
    si("avisosPos", x => pon("not.posicion", { "arriba-der": "sd", "abajo-izq": "ii", "abajo-centro": "ic" }[x]));
    si("avisosSonido", x => pon("not.sonido", !!x)); si("cheatsConfirmar", x => pon("ch.confirmar", !!x));
    si("acento", x => x && pon("ui.acento", x));
    si("verTiempo", x => pon("jg.verTiempo", !!x)); si("minimizarJugar", x => pon("jg.minimizar", !!x)); si("reloj", x => pon("ini.reloj", !!x));
    if (o.fondoCal && o.fondoCal !== "auto") pon("rend.calidad", o.fondoCal);
    if (o.fondoFps && +o.fondoFps !== 60) pon("rend.fps", +o.fondoFps);
    // El fondo elegido en el panel no quedaba en PREF: que no se pierda.
    if (!archivo && v["fondo.id"] && v["fondo.id"] !== "imagen" && P.escena === "estilo") { P.escena = v["fondo.id"]; guardar(); }
  }
  // Lo que no está en el catálogo pero también se exporta, importa y restablece.
  const OTROS = ["fondo", "fondoAnim", "adaptable", "diseno", "tema", "escena"];
  const otros = () => Object.fromEntries(OTROS.filter(k => k in P).map(k => [k, P[k]]));
  function ponerOtros(x) {
    if (!x) return;
    for (const k of OTROS) if (k in x) P[k] = x[k];
    guardar(); window.aplicarPref?.();
    const s = $("#fondoAnim"); if (s) { s.value = P.fondoAnim; s.dispatchEvent(new Event("change")); }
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

  aplicar();
  // Página al abrir REX (solo la primera vez en la sesión: al recargar manda «donde lo dejé»).
  if (!sessionStorage.getItem("rex-pagina") && P.paginaInicio === "biblioteca") sessionStorage.setItem("rex-pagina", "biblioteca");
  if (P.paginaInicio === "ultima" && !sessionStorage.getItem("rex-pagina") && localStorage.getItem("rex-ultima-pagina")) sessionStorage.setItem("rex-pagina", localStorage.getItem("rex-ultima-pagina"));
  addEventListener("beforeunload", () => { const p = sessionStorage.getItem("rex-pagina"); if (p) localStorage.setItem("rex-ultima-pagina", p); });
  window.RexAjustesClasico = { aplicar, aPref, migrar, otros, ponerOtros, DEF };
})();
