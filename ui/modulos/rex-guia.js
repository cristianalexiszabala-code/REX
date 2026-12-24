// REX · Copyright (C) 2026 CAZU · Licencia GPL-3.0-or-later (ver LICENSE).
// Guía de la pantalla Traducir: cuatro pasos y un solo «qué sigue» con el botón que toca.
// No traduce nada: mira el estado de app.js y muestra u oculta los botones de siempre.
// app.js avisa con RexGuia.analisis(…) al mirar un juego y RexGuia.pintar() al cambiar algo;
// integracion.js pasa los eventos de traducción por RexGuia.evento(…).
/* global trCarpeta, trCorriendo, trPausa, prov, PROV, CLAVES, JUEGOS, OLLAMA, OLLAMA_MODELOS, TR_PREF */
(() => {
  "use strict";
  const $ = s => document.querySelector(s), esc = s => String(s ?? "").replace(/[&<>"]/g, c => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" })[c]);
  let A = null, prueba = false; // A: último análisis, { cargando } o { error }

  // Juegos con traducción nueva que todavía no se ha puesto en el juego.
  const LS = "rex-tr-falta";
  let falta = {}; try { falta = JSON.parse(localStorage.getItem(LS) || "{}"); } catch (e) {}
  const guardar = () => { localStorage.setItem(LS, JSON.stringify(falta)); window.RexSigue?.pintar(); };
  const marcar = (c, si) => { if (si) falta[c] = falta[c] || 1; else delete falta[c]; guardar(); };
  // El avance (1 a 100) de lo que falta por poner, para el botón del juego. Una prueba nunca cuenta como completa.
  function anotar(a) {
    if (!falta[trCarpeta] || !a.unicas) return;
    const n = Math.max(1, Math.min(prueba ? 94 : 100, Math.floor(a.ya_traducidas / a.unicas * 100)));
    if (falta[trCarpeta] !== n) { falta[trCarpeta] = n; guardar(); }
  }

  const texto = s => s?.selectedOptions[0]?.textContent || "";
  const servicio = () => ({ ollama: "En tu PC", local: "Sin IA" })[prov] || $(`#proveedores [data-p="${prov}"]`)?.textContent || prov;
  const num = n => n.toLocaleString("es");
  const clic = s => () => $(s)?.click();
  const alli = s => { const e = $(s); e?.scrollIntoView({ behavior: "smooth", block: "center" }); e?.focus?.({ preventScroll: true }); };
  const elegir = p => () => $(`#trModos [data-m="${p}"]`).click();
  const JUEGO = "#trJuego", CARPETA = { t: "Elegir una carpeta", f: clic("#trCarpeta") };

  // { paso, titulo, detalle, ver: [botones de siempre, el primero es el principal], a, b: botones propios { t, f } }
  function estado() {
    if (trCorriendo) return { paso: 3, titulo: trPausa ? "La traducción está en pausa" : "Traduciendo el juego", detalle: "Puedes usar otras pantallas de REX mientras tanto. Lo traducido se va guardando solo.", ver: ["#btnPausa", "#btnCancelar"] };
    if (!trCarpeta) return { paso: 1, titulo: "Elige el juego que quieres traducir", detalle: "Búscalo en la lista. Si no está, elige su carpeta.", a: CARPETA };
    if (!A || A.cargando) return { paso: 1, titulo: "Mirando el juego…", detalle: "REX busca los textos y cuánto falta por traducir." };
    if (A.error) return { paso: 1, titulo: "REX no pudo leer este juego", detalle: A.error, a: CARPETA };
    if (A.unity || A.permiso) return { paso: 1, titulo: "Este juego necesita un paso antes", detalle: "Abajo te explico qué se pone en el juego y por qué. Se puede deshacer.", a: { t: A.unity ? "Poner el traductor en el juego" : A.permiso.boton, f: clic(A.unity ? "#trUnityPoner" : "#trPermiso") } };
    const deshacer = A.respaldo ? ["#btnDeshacer"] : [];
    const jugar = JUEGOS.some(j => j.carpeta === trCarpeta) ? { t: "▶ Jugar", f: () => window.jugar(JUEGOS.find(j => j.carpeta === trCarpeta).id) } : null;
    if (!A.unicas) return A.motor === "Unity"
      ? { paso: 3, titulo: "Abre el juego y juega un rato", detalle: "Deja REX abierto: lo que salga en pantalla se traduce en vivo y se anota aquí.", a: jugar, ver: deshacer }
      : { paso: 2, titulo: "No encontré textos para traducir", detalle: "Revisa que el idioma en «De» sea el que trae el juego.", a: { t: "Cambiar el idioma", f: () => alli("#trOrigen") }, ver: deshacer };
    const quedan = Math.max(0, A.unicas - A.ya_traducidas), nueva = !!falta[trCarpeta], destino = texto($("#trDestino"));
    if (!quedan && A.respaldo && !nueva) {
      // Corrector de frases dentro del juego: true = puesto, false = traducido antes de que existiera.
      const tecla = A.tecla_corregir || "F8";
      const corregir = A.corregir === true ? ` Si una frase suena rara, pulsa ${tecla} dentro del juego y corrígela.` : A.corregir === false ? ` Para corregir frases jugando con ${tecla}, pulsa otra vez «Aplicar al juego».` : "";
      return { paso: 5, titulo: "Listo: el juego ya está traducido", detalle: "Ábrelo y juega. Si algo no te gusta, «Deshacer» lo deja como estaba." + corregir, a: jugar, b: window.RexParche && { t: "Compartir la traducción", f: () => window.RexParche.crear() }, ver: A.corregir === false ? ["#btnAplicar", ...deshacer] : deshacer };
    }
    if (!quedan) return { paso: 4, titulo: "Solo falta ponerla en el juego", detalle: "La traducción está lista. REX guarda una copia del original antes de escribir.", ver: ["#btnAplicar", ...deshacer] };
    if (prueba && nueva) return { paso: 4, titulo: "La prueba está lista", detalle: "Ponla en el juego y mira cómo queda el comienzo. Si te gusta, vuelve y traduce el resto.", ver: ["#btnAplicar", "#btnIniciar", ...deshacer] };
    // Lo poco que no quiso salir no debe dejar al jugador sin su traducción.
    if (nueva && quedan <= A.unicas * .05) return { paso: 4, titulo: "Casi todo está traducido", detalle: `Quedaron ${num(quedan)} textos sin traducir. Puedes ponerla así o intentarlo otra vez.`, ver: ["#btnAplicar", "#btnIniciar", ...deshacer] };
    if (prov === "ollama" && OLLAMA && !OLLAMA.conectado) return { paso: 2, titulo: "Para traducir en tu PC falta Ollama", detalle: "Es un programa gratis: instálalo o ábrelo y pulsa «Ya lo abrí». También puedes traducir sin IA, que no necesita instalar nada.", a: { t: "Traducir sin IA", f: elegir("local") }, b: { t: "Ya lo abrí", f: () => window.comprobarOllama() }, c: { t: "Descargar Ollama ↗", f: () => pagina("ollama") } };
    if (prov === "ollama" && OLLAMA && !OLLAMA_MODELOS.length) return { paso: 2, titulo: "A Ollama le falta un modelo", detalle: "Abre una terminal y escribe «ollama pull qwen3.5:4b». También puedes traducir sin IA, que no necesita nada.", a: { t: "Traducir sin IA", f: elegir("local") }, b: { t: "Ya lo tengo", f: () => window.comprobarOllama() } };
    if (PROV[prov].clave && !CLAVES[prov]) return { paso: 2, titulo: `Falta tu clave de ${servicio()}`, detalle: "Es como una contraseña que te da su página. Cópiala y pégala abajo, en «Clave de la API».", a: { t: "Conseguir la clave ↗", f: () => { pagina(prov); alli("#trClave"); } } };
    const aplicar = A.ya_traducidas ? ["#btnAplicar"] : [];
    return { paso: 3, titulo: A.ya_traducidas ? "Sigue donde ibas" : "Todo listo para traducir", detalle: `Faltan ${num(quedan)} textos, del ${texto($("#trOrigen"))} al ${destino}.` + (A.ya_traducidas ? "" : " Con «Probar con el comienzo» ves cómo queda antes de traducirlo todo."), ver: ["#btnIniciar", "#btnPrueba", ...aplicar, ...deshacer] };
  }
  const pagina = s => invoke("abrir_clave", { servicio: s }).catch(e => aviso(String(e), "var(--bad)")); // eslint-disable-line no-undef

  const PASOS = ["Juego", "Cómo traducir", "Traducir", "Poner en el juego"], IR = [JUEGO, "#trModos", "#btnIniciar", "#btnAplicar"];
  const SIEMPRE = ["#btnIniciar", "#btnPrueba", "#btnPausa", "#btnCancelar", "#btnAplicar", "#btnDeshacer"];
  const caja = $("#trGuia"), barra = $("#trPasos"), propios = $("#trPropios");
  barra.innerHTML = PASOS.map((p, i) => `<li><button data-i="${i}"><i>${i + 1}</i><span><b>${p}</b><small data-no-traducir></small></span></button></li>`).join("");
  barra.onclick = e => { const b = e.target.closest("button"); if (b) alli(IR[b.dataset.i]); };

  function pintar() {
    const e = estado(), ver = e.ver || [], j = JUEGOS.find(x => x.carpeta === trCarpeta);
    const pct = A?.unicas ? Math.floor(A.ya_traducidas / A.unicas * 100) + " %" : "";
    const sub = [trCarpeta ? j?.nombre || trCarpeta.split(/[\\/]/).pop() : "", window.RexIdioma?.t?.(servicio()) || servicio(), trCorriendo ? $("#pct").textContent : pct, ""];
    [...barra.children].forEach((li, i) => {
      li.className = i + 1 < e.paso ? "hecho" : i + 1 === e.paso ? "ahora" : "";
      li.firstElementChild.toggleAttribute("aria-current", i + 1 === e.paso);
      li.querySelector("i").textContent = i + 1 < e.paso ? "✓" : i + 1;
      const s = li.querySelector("small"); if (s.textContent !== sub[i]) s.textContent = sub[i];
    });
    if ($("#trAhora").textContent !== e.titulo) { $("#trAhora").textContent = e.titulo; }
    $("#trAhoraTxt").textContent = e.detalle;
    SIEMPRE.forEach(s => { const b = $(s), i = ver.indexOf(s); b.hidden = i < 0; b.classList.toggle("sec", i !== 0 || !!e.a); b.style.order = i; });
    const mios = [e.a, e.b, e.c].filter(Boolean), firma = mios.map(b => b.t).join("|");
    if (propios.dataset.f !== firma) { propios.dataset.f = firma; propios.innerHTML = mios.map((b, i) => `<button class="boton${i ? " sec" : ""}" data-b="${i}">${esc(b.t)}</button>`).join(""); }
    propios.hidden = !mios.length;
    propios.onclick = x => { const b = x.target.closest("[data-b]"); if (b) mios[b.dataset.b].f(); };
    caja.dataset.paso = e.paso;
    // Qué forma conviene para empezar: con Ollama listo, tu PC; si no, sin IA.
    const mejor = OLLAMA?.conectado && OLLAMA_MODELOS.length ? "ollama" : "local";
    document.querySelectorAll("#trModos button").forEach(b => b.querySelector("em").hidden = b.dataset.m !== mejor);
    $("#trClaveIr").hidden = !PROV[prov].clave;
  }

  /* ---------- ¿en qué idioma está el juego? ---------- */
  // Solo por el alfabeto, que no falla: japonés, coreano, ruso o chino marcados como «Inglés».
  function alfabeto(muestras) {
    const t = (muestras || []).join(""), n = r => (t.match(r) || []).length;
    if (n(/[\u3041-\u30ff]/g) >= 3) return "ja";
    if (n(/[\uac00-\ud7af]/g) >= 3) return "ko";
    if (n(/[\u0400-\u04ff]/g) >= 6) return "ru";
    return n(/[\u4e00-\u9fff]/g) >= 8 ? "zh" : null;
  }
  const revisados = new Set();
  function idioma(a) {
    const s = $("#trOrigen"), hoy = s.value, m = a.muestras;
    // Al revés: quedó en japonés (o ruso…) de otro juego y este viene en letras latinas.
    const latino = ["ja", "ko", "zh", "ru"].includes(hoy) && m.length >= 3 && !/[\u0400-\u04ff\u3041-\u30ff\u4e00-\u9fff\uac00-\ud7af]/.test(m.join(""));
    const es = latino ? "en" : alfabeto(m);
    // Con algo ya traducido no se toca: la memoria va por idioma y parecería que se perdió.
    if (!es || es === hoy || a.ya_traducidas || revisados.has(trCarpeta) || (es === "zh" && ["ja", "ko"].includes(hoy)) || es === $("#trDestino").value) return;
    revisados.add(trCarpeta);
    s.value = es; s.dispatchEvent(new Event("change"));
    aviso(`El juego está en ${texto(s).toLowerCase()}: ya cambié el idioma en «De».`); // eslint-disable-line no-undef
  }

  function analisis(a) {
    A = a; if (a.cargando) prueba = false;
    anotar(a); pintar();
    if (a.muestras) idioma(a);
  }
  function evento(que, d) {
    if (que === "traduccion-terminada") { if (d.hechas > (d.desde_memoria || 0)) marcar(trCarpeta, true); prueba = !!d.prueba && !d.cancelado; }
    else if (que === "traduccion-aplicada") { marcar(d.carpeta, false); prueba = false; }
    else if (que === "traduccion-quitada") marcar(d.carpeta, true); // sigue en la memoria: se puede volver a poner
    else return;
    pintar();
  }

  $("#trClaveIr").onclick = e => { e.preventDefault(); pagina(prov); };
  $("#trClave").addEventListener("input", pintar);
  new MutationObserver(() => { if (trCorriendo) barra.children[2].querySelector("small").textContent = $("#pct").textContent; }).observe($("#pct"), { childList: true });
  // Quien eligió una forma a mano la conserva; si nunca tradujo y no hay Ollama, empieza con la que no pide nada.
  document.querySelectorAll("#trModos button, #proveedores button").forEach(b => b.addEventListener("click", () => { TR_PREF.elegido = true; localStorage.setItem("rex-trad", JSON.stringify(TR_PREF)); }));
  function ollama() {
    if (OLLAMA && !OLLAMA.conectado && prov === "ollama" && !TR_PREF.elegido && !TR_PREF.ultimo) return window.elegirProv("local");
    pintar();
  }
  window.RexGuia = { pintar, analisis, evento, ollama, alfabeto, falta: c => falta[c] || 0 };
  ollama();
})();
