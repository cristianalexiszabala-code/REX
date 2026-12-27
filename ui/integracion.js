// REX · Copyright (C) 2026 CAZU · Licencia GPL-3.0-or-later (ver LICENSE).
// REX · une los módulos nuevos (fondos WebGL, perfiles con voz, sonidos y mascota) con la app.
// Carga después de app.js y usa sus funciones globales (PREF, aplicarPref, tema, jugando…).
"use strict";
(async () => {
  const VERSION = "0.48.0";
  const NOVEDADES = [
    "Arreglado: al conectar el celular para jugar con Moonlight salía un error en vez de preguntarte",
    "Arreglado: los avisos de «¿Seguro?» (quitar juego, guardar partida, aplicar traducción…) ahora sí esperan tu respuesta",
    "Arreglado en el teléfono: borrar un juego o salir de él ahora sí pregunta antes",
  ];
  for (const [k, v] of Object.entries({ adaptable: true, sonidos: true, mascota: true, mascotaTipo: "gato", fondoCal: "auto", fondoFps: 60, fondoAnim: "suave" }))
    if (PREF[k] === undefined) PREF[k] = v;

  /* ---------- fondo propio guardado en IndexedDB (solo en este PC) ---------- */
  const bd = () => new Promise((ok, mal) => { const r = indexedDB.open("rex", 1); r.onupgradeneeded = () => r.result.createObjectStore("archivos"); r.onsuccess = () => ok(r.result); r.onerror = () => mal(r.error); });
  const leerArchivo = async k => { const d = await bd(); return new Promise(ok => { const r = d.transaction("archivos").objectStore("archivos").get(k); r.onsuccess = () => ok(r.result); r.onerror = () => ok(null); }); };
  const guardarArchivo = async (k, v) => { const d = await bd(); return new Promise((ok, mal) => { const t = d.transaction("archivos", "readwrite"); t.objectStore("archivos").put(v, k); t.oncomplete = ok; t.onerror = () => mal(t.error); }); };
  const LIMITES = { imagen: 20, gif: 20, video: 60 }; // MB

  /* ---------- fondos ---------- */
  let fondo = null, medio = null, app = null, mochi = null;
  window.REX_MASCOTA = () => mochi; // la usa el juego «Atrapa palabras»
  const idFondo = () => (PREF.escena === "estilo" ? PREF.tema : PREF.escena);
  function quitarMedio() { if (medio) { medio.remove(); medio = null; } }
  async function ponerPropio(archivo) {
    quitarMedio();
    if (!archivo) return false;
    const tipo = archivo.type.startsWith("video/") ? "video" : archivo.type === "image/gif" ? "gif" : "imagen";
    if (tipo === "imagen") { await fondo.imagen(archivo, PREF.fondoAnim); fondo.reanudar(); return true; }
    const url = URL.createObjectURL(archivo);
    medio = document.createElement(tipo === "video" ? "video" : "img");
    Object.assign(medio, tipo === "video" ? { src: url, muted: true, loop: true, autoplay: true, playsInline: true } : { src: url });
    medio.className = "rex-fondo-propio";
    $("#fondo").append(medio);
    fondo.pausar();
    return true;
  }
  if (window.RexFondos) {
    window.REX_FONDO = true;
    $$("#fondo > *").forEach(e => (e.style.display = "none"));
    fondo = RexFondos.montar($("#fondo"), idFondo() === "propio" ? "agujero" : idFondo(), { calidad: PREF.fondoCal, fpsMax: +PREF.fondoFps });
    if (fondo.info().gpuDebil) document.documentElement.dataset.rxGpu = "debil"; // modo ligero en «auto» (estilos.css, vidrio barato)
    fondo.quieto?.(!!window.RexAjustes?.v?.["rend.quieto"]);
    const caja = $("#listaFondos");
    for (const f of RexFondos.lista)
      caja.insertAdjacentHTML("beforeend", `<button class="tema" data-escena="${f.id}" title="${esc(f.desc)}"><div class="muestra" style="background:#000 url(capturas/${f.id}.jpg) center/cover"></div><div class="nombre">${esc(f.nombre)}</div></button>`);
    caja.insertAdjacentHTML("beforeend", `<button class="tema" data-escena="propio" hidden><div class="muestra" style="background:linear-gradient(135deg,#333,#111)"></div><div class="nombre">Mi fondo <span>🖼</span></div></button>`);
    if (PREF.escena === "propio") {
      const a = await leerArchivo("fondo-propio").catch(() => null);
      if (!(a && (await ponerPropio(a).catch(() => false)))) { PREF.escena = "estilo"; guardarPref(); fondo.cambiar(idFondo()); }
    }
    $('[data-escena="propio"]').hidden = PREF.escena !== "propio";
    $("#fondoCalidad").value = PREF.fondoCal; $("#fondoFps").value = String(PREF.fondoFps);
    // v0.36: cómo se anima tu imagen (suave, fuego o calma)
    const selAnim = $("#fondoAnim"); if (selAnim) { selAnim.value = PREF.fondoAnim || "suave"; selAnim.onchange = () => { PREF.fondoAnim = selAnim.value; guardarPref(); if (PREF.escena === "propio") fondo.imagen(null, PREF.fondoAnim); }; }
  }
  // Lo usa rex-fondo-escritorio.js para llevar el fondo de ahora al escritorio de Windows.
  window.REX_FONDO_DATOS = { fondo: () => fondo, propio: () => leerArchivo("fondo-propio") };
  function elegirFondo(id) {
    PREF.escena = id; guardarPref(); aplicarPref();
    if (!fondo) return;
    if (id !== "propio") { quitarMedio(); fondo.reanudar(); fondo.cambiar(idFondo()); }
    if (app?.perfil && id !== "propio") { app.perfil.prefs.fondo = idFondo(); app.guardar(); }
    window.RexAjustesPagina?.fondo(); // que el panel no lo devuelva al de antes
  }
  window.escena = elegirFondo;
  // Píldora de arriba: el fondo que se ve ahora (antes decía el tema viejo). Clic = Ajustes.
  window.pintarPildora = () => {
    const p = $("#pildoraTema"); if (!p || !window.RexFondos) return false;
    const id = window.RexVivos?.fondoAuto() || window.RexAjustes?.v?.["fondo.id"] || (PREF.escena === "propio" ? "propio" : idFondo());
    const f = RexFondos.lista.find(x => x.id === id);
    p.textContent = "Fondo: " + (f ? f.nombre : id === "propio" || id === "imagen" ? "tu imagen" : id);
    p.style.cursor = "pointer"; p.title = "Cambiar el fondo"; p.onclick = () => ir("ajustes");
    return true;
  };
  $$(".tema[data-escena]").forEach(t => (t.onclick = () => { elegirFondo(t.dataset.escena); aviso("Fondo: " + t.querySelector(".nombre").textContent.trim()); }));
  const temaViejo = window.tema;
  window.tema = n => { temaViejo(n); if (PREF.escena === "estilo") fondo?.cambiar(n); document.dispatchEvent(new Event("rex-tema-cambiado")); };
  $$(".tema[data-tema]").forEach(t => (t.onclick = () => { tema(t.dataset.tema); aviso("Estilo " + NOMBRE_TEMA[t.dataset.tema] + " aplicado"); }));

  $("#fondoImagen").onclick = () => {
    const inp = Object.assign(document.createElement("input"), { type: "file", accept: "image/png,image/jpeg,image/webp,image/gif,video/mp4,video/webm" });
    inp.onchange = async () => {
      const a = inp.files[0]; if (!a) return;
      const tipo = a.type.startsWith("video/") ? "video" : a.type === "image/gif" ? "gif" : a.type.startsWith("image/") ? "imagen" : null;
      if (!tipo) return aviso("Ese archivo no es una imagen ni un video", "var(--bad)");
      if (a.size > LIMITES[tipo] * 1048576) return aviso(`Muy pesado: el límite para ${tipo === "video" ? "videos" : tipo === "gif" ? "GIF" : "imágenes"} es ${LIMITES[tipo]} MB`, "var(--bad)");
      try {
        await ponerPropio(a);
        await guardarArchivo("fondo-propio", a);
        PREF.escena = "propio"; guardarPref(); aplicarPref();
        $('[data-escena="propio"]').hidden = false;
        aviso("🖼 Tu fondo quedó puesto");
        window.RexAjustesPagina?.fondo();
      } catch (e) { aviso("No pude usar ese archivo: " + e, "var(--bad)"); }
    };
    inp.click();
  };
  $("#fondoCalidad").onchange = e => { PREF.fondoCal = e.target.value; guardarPref(); fondo?.calidad(PREF.fondoCal); if (app?.perfil) { app.perfil.prefs.calidad = PREF.fondoCal; app.guardar(); } };
  $("#fondoFps").onchange = e => { PREF.fondoFps = +e.target.value; guardarPref(); fondo?.fps(PREF.fondoFps); if (app?.perfil) { app.perfil.prefs.fps = PREF.fondoFps; app.guardar(); } };

  /* Pausa: al minimizar, mientras juegas, o si la IA local traduce (comparte GPU con el juego). */
  let pausaIA = false;
  const pausar = si => { if (!fondo) return; if (si) { fondo.pausar(); medio?.pause?.(); } else if (PREF.fondo && PREF.anim) { if (PREF.escena === "propio" && medio) { if (!enJuego()) medio.play?.(); } else fondo.reanudar(); } };
  /* Modo juego de los fondos (v0.38.3): con un juego abierto desde REX o cualquier programa a pantalla
     completa, el fondo se para del todo (o va lento, según Ajustes) y se quitan los desenfoques. */
  let pantallaCompleta = false, despedida = 0;
  const enJuego = () => jugando.size > 0 || pantallaCompleta;
  /* Animaciones que no acaban nunca: se congelan mientras juegas. Las finitas no se tocan (las
     tarjetas entran desde invisibles y se quedarían así). */
  const quietas = new Set();
  const congelar = () => {
    if (!enJuego() || window.RexAjustes?.v?.["rend.modoJuego"] === "nada") return;
    for (const a of document.getAnimations?.() || []) if (a.playState === "running" && a.effect?.getTiming().iterations === Infinity) { a.pause(); quietas.add(a); }
  };
  const soltar = () => { quietas.forEach(a => { if (a.playState === "paused") a.play(); }); quietas.clear(); };
  addEventListener("blur", congelar);
  const modoJuego = () => {
    const si = enJuego(), mj = window.RexAjustes?.v?.["rend.modoJuego"] || "pausar";
    if (si && mj !== "nada") { congelar(); setTimeout(congelar, 3000); } else soltar();
    window.RexNavidad?.juego(si);
    if (mj !== "nada") fondo?.modoJuego?.(si, mj);
    // La mascota alcanza a despedirse antes de quedarse quieta.
    const falta = despedida - performance.now();
    if (si && falta > 0) setTimeout(modoJuego, falta + 50);
    if (si) { if (falta <= 0) mochi?.pausar(); if (mj !== "nada") medio?.pause?.(); } else { mochi?.reanudar(); if (PREF.fondo && PREF.anim && !pausaIA) medio?.play?.(); }
  };
  TAURI?.event?.listen?.("rex://pantalla-completa", e => { pantallaCompleta = !!e.payload; modoJuego(); });
  setInterval(() => { const ia = typeof trCorriendo !== "undefined" && trCorriendo && prov === "ollama"; if (ia !== pausaIA) { pausaIA = ia; pausar(ia); } }, 2000);
  if (TAURI?.window) { const w = TAURI.window.getCurrentWindow(); w.onResized(async () => { const m = await w.isMinimized(); pausar(m); if (m) mochi?.pausar(); else if (!enJuego()) mochi?.reanudar(); }); }

  /* ---------- sonidos y mascota ---------- */
  if (window.RexSonidos) RexSonidos.enlazar(document);
  let cargandoMascota = false;
  // Ajustes › Mascota: tamaño, consejos, física, reacciones y apartarse.
  const ajustarMascota = () => {
    const v = window.RexAjustes?.v; if (!mochi || !v) return;
    mochi.setEstilo(v["masc.estilo"] || "hd");
    mochi.setEscala(+v["masc.tamano"] || 3);
    pintarEstilo();
    mochi.configurar({ cadaConsejo: +v["masc.consejos"] || 240, fisica: v["masc.fisica"] !== false, reacciones: v["masc.reacciones"] !== false, apartarse: v["masc.apartarse"] !== false });
  };
  // Ajustes › Perfil, voz y mascota: el mismo ajuste masc.estilo, con el dibujo de la mascota elegida.
  function pintarEstilo() {
    const c = $("#mascotaEstilo"), hoy = window.RexAjustes?.v?.["masc.estilo"] || "hd"; if (!c) return;
    c.querySelectorAll("[data-v]").forEach(b => { b.setAttribute("aria-pressed", b.dataset.v === hoy); b.onclick = () => window.RexAjustar({ "masc.estilo": b.dataset.v }); });
    window.RexMascota?.muestras(c, PREF.mascotaTipo || "gato");
  }
  let extras = function () {
    $("#fondo").style.display = PREF.fondo ? "" : "none";
    if (fondo) { if (!PREF.fondo || !PREF.anim) pausar(true); else if (!pausaIA) pausar(false); }
    if (window.RexSonidos) RexSonidos.activo = !!PREF.sonidos;
    // La mascota se carga solo si está activa (ahorra leer ~97 KB al abrir REX con la mascota apagada).
    if (PREF.mascota && !window.RexMascota && !cargandoMascota) {
      cargandoMascota = true;
      // Primero los dibujos HD (si fallan, quedan los clásicos en pixel) y luego el módulo.
      const cargar = (src, bien, mal) => { const s = document.createElement("script"); s.src = src; s.onload = bien; s.onerror = mal; document.head.append(s); };
      const modulo = () => window.RexMascota ? extras() : cargar("modulos/rex-mascota.js", () => extras(), () => { cargandoMascota = false; });
      cargar("modulos/rex-mascota-hd.js", () => cargar("modulos/rex-mascota-premio.js", modulo, modulo), modulo);
    }
    if (window.RexMascota) {
      if (PREF.mascota && !mochi) mochi = new RexMascota({ personaje: PREF.mascotaTipo, escala: 3, plataformas: ".tarjeta", zIndex: 50 });
      if (mochi) window.RexCompanero?.iniciar({ mochi, stats: () => app?.perfil?.stats, ajustar: x => window.RexAjustar(x) });
      ajustarMascota();
      if (mochi) PREF.mascota ? mochi.mostrar() : mochi.ocultar();
    }
  }
  const aplicarViejo = window.aplicarPref;
  window.aplicarPref = () => { aplicarViejo(); extras(); };
  $("#mascotaSel").value = PREF.mascotaTipo;
  $("#mascotaSel").onchange = e => window.RexAjustar({ "masc.personaje": e.target.value, "masc.activa": true });
  aplicarPref();

  /* ---------- avisos de la app ---------- */
  // La mascota se preocupa con cualquier aviso de error (color --bad).
  const avisoViejo = window.aviso;
  window.aviso = (texto, color) => {
    if (window.RexVivos?.guardarAviso(() => avisoViejo(texto, color))) return;
    avisoViejo(texto, color); window.RexVivos?.avisoWindows(texto);
    if (/--bad/.test(color || "")) mochi?.reaccionar("mal");
  };
  window.RexContar = (que, n) => app?.registrar(que, n);
  window.REX_EVENTO = (que, d) => {
    window.RexSigue?.evento(que, d); // primero: «Para ti» usa su misma consulta
    window.RexParaTi?.evento(que, d);
    window.RexAvance?.evento(que, d);
    window.RexSala?.evento(que, d);
    window.RexGuia?.evento(que, d);
    if (que === "juego-abierto") { if (mochi && PREF.mascota) { despedida = performance.now() + 2200; mochi.reaccionar("adios"); } modoJuego(); window.RexPremios?.juegoAbierto(d.juego); app?.registrar("juego"); }
    if (que === "juego-cerrado") { window.RexPremios?.juegoAbierto(d.juego); modoJuego(); mochi?.reaccionar("hola"); window.RexVivos?.soltarAvisos(); if (d.minutos) app?.registrar("minutos", d.minutos); }
    if (que === "traduccion-terminada") {
      // Solo cuenta como traducción la que llegó al final con textos nuevos; los de la memoria ya se contaron antes.
      const nuevas = Math.max(0, d.hechas - (d.desde_memoria || 0)), completa = !d.cancelado && !d.prueba && d.total > 0 && d.hechas + d.fallidas >= d.total;
      if (nuevas) app?.registrar("textos", nuevas);
      if (!completa) { if (d.prueba && !d.cancelado) mochi?.reaccionar("bien", "¡Prueba lista! Ponla en el juego y mira cómo queda."); return; }
      mochi?.reaccionar(d.fallidas ? "mal" : "bien", d.fallidas ? "Terminé, pero algunas frases fallaron." : "¡Traducción lista!");
      if (!d.fallidas && nuevas) window.RexVivos?.confeti();
      if (nuevas) app?.registrar("traduccion");
      if (aj("tr.avisar", true)) app?.avisar(d.fallidas ? "Traducción terminada con avisos" : "Traducción terminada", { tipo: d.fallidas ? "aviso" : "ok", detalle: `${d.hechas} de ${d.total} textos`, dicho: d.fallidas ? "Terminé de traducir, pero algunas frases fallaron." : "Terminé de traducir." });
    }
    if (que === "cheat-guardado") { mochi?.reaccionar("bien"); app?.registrar("cheat"); app?.registrar("guardado"); app?.avisar("Partida guardada", { tipo: "ok", detalle: `${d.cambios.length} cambio(s) · copia hecha`, voz: false }); }
  };

  /* ---------- Ctrl+K ---------- */
  if (typeof COMANDOS !== "undefined") {
    COMANDOS.push(["Ver solo el fondo", () => window.RexSoloFondo?.entrar()], ["Centro de cuentas", () => app?.abrirCentro()], ["Cambiar de perfil", () => app?.cambiarPerfil()], ["Ver la intro", () => app?.verIntro()]);
    for (const f of window.RexFondos?.lista || []) if (!COMANDOS.some(c => c[0] === "Fondo: " + f.nombre)) COMANDOS.push(["Fondo: " + f.nombre, () => elegirFondo(f.id)]);
  }

  /* ---------- modo adaptable: REX se ajusta a cómo y dónde lo usas ---------- */
  const AYUDA_PAGINA = {
    biblioteca: "Aquí están tus juegos. Pulsa uno para jugar con el acelerador, traducirlo o abrir sus trucos.",
    monitor: "En Mi PC ves cuánto usan la CPU, la GPU y la RAM, y la temperatura. Si algo va al límite, te doy un consejo.",
    motores: "Elige la carpeta de un juego y te digo qué motor usa y qué puedo hacer con él.",
    traducir: "Elige un juego y un traductor. Abajo ves en vivo qué frase va traduciendo y cuánto falta.",
    guardados: "Elige una partida y cambia lo que quieras (si el juego está abierto, te aviso). Siempre hago una copia antes.",
    ajustes: "Aquí cambias el fondo, la voz, la mascota y cómo me comporto.",
    emuladores: "Elige una consola y abre tu juego. Yo no traigo juegos ni BIOS: usas los tuyos.",
  };
  const vistas = JSON.parse(localStorage.getItem("rex-vistas") || "{}");
  const irViejo = window.ir;
  window.ir = pag => {
    irViejo(pag);
    if (PREF.adaptable && AYUDA_PAGINA[pag] && !vistas[pag]) {
      vistas[pag] = 1; localStorage.setItem("rex-vistas", JSON.stringify(vistas));
      setTimeout(() => (mochi && PREF.mascota ? mochi.darConsejo(AYUDA_PAGINA[pag]) : aviso("💡 " + AYUDA_PAGINA[pag])), 400);
    }
  };
  $$(".nav-item").forEach(b => (b.onclick = () => ir(b.dataset.pag)));
  $$("[data-ir]").forEach(b => (b.onclick = () => ir(b.dataset.ir)));
  const adapt = { bateria: false, noche: false, lento: 0, bajado: false };
  function pintarAdapt() {
    const v = [];
    if (adapt.bateria) v.push("🔋 ahorro de batería");
    if (adapt.noche) v.push("🌙 modo noche");
    if (adapt.bajado) v.push("🐢 fondo más ligero porque iba lento");
    $("#adaptEstado").textContent = PREF.adaptable && v.length ? "Ahora: " + v.join(" · ") : "";
    document.body.classList.toggle("noche", !!(PREF.adaptable && adapt.noche));
    if (!fondo) return;
    const cal = PREF.adaptable && (adapt.bateria || adapt.bajado) ? "baja" : PREF.fondoCal;
    const fps = PREF.adaptable && adapt.bateria ? 30 : +PREF.fondoFps;
    fondo.calidad(cal); fondo.fps(fps);
  }
  navigator.getBattery?.().then(b => {
    const f = () => { adapt.bateria = !b.charging && b.level < 0.95; pintarAdapt(); };
    b.onchargingchange = b.onlevelchange = f; f();
  });
  const reloj = () => { const h = new Date().getHours(), n = h >= 22 || h < 6; if (n !== adapt.noche) { adapt.noche = n; pintarAdapt(); } };
  reloj(); setInterval(reloj, 60000);
  setInterval(() => {
    if (!PREF.adaptable || !fondo || adapt.bajado || document.hidden) return;
    const i = fondo.info(); if (i.pausado || !i.fps) return;
    adapt.lento = i.fps < 24 ? adapt.lento + 1 : 0;
    if (adapt.lento >= 3) { adapt.bajado = true; pintarAdapt(); aviso("🐢 El fondo iba lento; bajé su calidad para que REX vaya fluido"); }
  }, 4000);
  const extrasViejo = extras;
  extras = () => { extrasViejo(); pintarAdapt(); };

  /* ---------- monitor de CPU, RAM, GPU y temperatura ---------- */
  const MON_N = 60, monHist = { cpu: [], gpu: [], ram: [], temp: [] };
  const gb = b => (b / 1073741824).toFixed(1);
  function chispa(k, v, max) {
    const h = monHist[k]; h.push(v ?? 0); if (h.length > MON_N) h.shift();
    const c = $(`#mon-${k} canvas`), g = c.getContext("2d"), dpr = devicePixelRatio || 1;
    const W = c.clientWidth * dpr, H = c.clientHeight * dpr; if (c.width !== W) { c.width = W; c.height = H; }
    const col = getComputedStyle(document.body).getPropertyValue("--accent").trim() || "#a78bfa";
    g.clearRect(0, 0, W, H); g.beginPath();
    h.forEach((x, i) => { const px = W - (h.length - 1 - i) * (W / (MON_N - 1)), py = H - (Math.min(x, max) / max) * (H - 4) - 2; i ? g.lineTo(px, py) : g.moveTo(px, py); });
    g.strokeStyle = col; g.lineWidth = 2 * dpr; g.lineJoin = "round"; g.stroke();
    g.lineTo(W, H); g.lineTo(W - (h.length - 1) * (W / (MON_N - 1)), H); g.closePath();
    const gr = g.createLinearGradient(0, 0, 0, H); gr.addColorStop(0, col + "55"); gr.addColorStop(1, col + "00"); g.fillStyle = gr; g.fill();
  }
  function monPoner(k, v, texto, sub, max, aviso) {
    $(`#mon-${k} b`).textContent = texto; $(`#mon-${k} small`).textContent = sub || "";
    $(`#mon-${k}`).classList.toggle("caliente", !!aviso); chispa(k, v, max);
  }
  function pintarMonitor(s) {
    monPoner("cpu", s.cpu_percent, s.cpu_percent.toFixed(0) + " %", `${(s.cpu_freq_mhz / 1000).toFixed(2)} GHz · ${s.cpu_per_core.length} hilos`, 100, s.cpu_percent > 90);
    const g = s.gpu_percent;
    monPoner("gpu", g, g == null ? "n/d" : g.toFixed(0) + " %", s.gpu_shared_bytes != null ? `Memoria: ${gb(s.gpu_dedicated_bytes)} GB propia + ${gb(s.gpu_shared_bytes)} GB compartida` : "", 100, g > 95);
    const rp = 100 * s.ram_used_bytes / s.ram_total_bytes;
    monPoner("ram", rp, rp.toFixed(0) + " %", `${gb(s.ram_used_bytes)} de ${gb(s.ram_total_bytes)} GB`, 100, rp > 90);
    const t = s.temperatures.length ? Math.max(...s.temperatures.map(x => x.celsius)) : null;
    const tMax = +aj("mon.alertaTemp", 90);
    const enF = aj("idioma.temperatura", "c") === "f", grados = c => enF ? (c * 9 / 5 + 32).toFixed(0) + " °F" : c.toFixed(0) + " °C";
    monPoner("temp", t, t == null ? "n/d" : grados(t), s.temperatures.map(x => x.label).join(", ") || "Windows no da este sensor", 105, t > tMax);
    if (t > tMax && Date.now() - (pintarMonitor.ult || 0) > 300000) { pintarMonitor.ult = Date.now(); aviso(`🌡 Temperatura alta: ${grados(t)} (tu límite es ${grados(tMax)})`, "var(--warn)"); }
    $("#monNucleos").innerHTML = s.cpu_per_core.map((c, i) => `<i title="Hilo ${i + 1}: ${c.toFixed(0)} %" style="--v:${Math.min(100, c).toFixed(0)}%"></i>`).join("");
    const j = s.game;
    $("#monJuego").innerHTML = j ? `🎮 <b>Juego abierto</b> · CPU ${j.cpu_percent.toFixed(0)} % · RAM ${gb(j.ram_bytes)} GB${j.gpu_percent != null ? ` · GPU ${j.gpu_percent.toFixed(0)} %` : ""}`
      : "🎮 Abre un juego desde Juegos para ver cuánto usa él solo.";
    $("#monBateria").textContent = s.battery ? (s.battery.plugged_in ? "🔌 Enchufado" : `🔋 ${s.battery.percent ?? "?"} %: con batería, la GPU rinde menos`) : "";
    const consejo = rp > 90 ? "La RAM está casi llena: cierra el navegador u otros programas antes de jugar."
      : t > tMax ? "Temperatura alta: pon el portátil sobre una superficie dura y limpia sus rejillas."
      : g > 95 && s.cpu_percent < 50 ? "La GPU va al máximo: baja la resolución o usa reescalado (RSR o FSR) para ganar FPS."
      : s.cpu_percent > 90 ? "La CPU va al máximo: cierra programas en segundo plano." : "";
    $("#monConsejo").textContent = consejo ? "💡 " + consejo : "✓ Todo en orden.";
  }
  if (TAURI) TAURI.event.listen("rex://monitor", e => pintarMonitor(e.payload));
  const irMon = window.ir;
  window.ir = pag => { irMon(pag); if (TAURI) invoke("monitor_visible", { si: pag === "monitor" }).catch(() => {}); };
  $$(".nav-item").forEach(b => (b.onclick = () => ir(b.dataset.pag)));
  document.addEventListener("visibilitychange", () => TAURI && invoke("monitor_visible", { si: !document.hidden && $("#pag-monitor").classList.contains("visible") }).catch(() => {}));
  if (!TAURI) { let t = 0; setInterval(() => { if (!$("#pag-monitor").classList.contains("visible")) return; t++; pintarMonitor({ cpu_percent: 30 + 20 * Math.sin(t / 5), cpu_per_core: Array.from({ length: 16 }, (_, i) => 50 + 45 * Math.sin(t / 3 + i)), cpu_freq_mhz: 3800, gpu_percent: 60 + 30 * Math.sin(t / 7), gpu_dedicated_bytes: 1.1 * 2 ** 30, gpu_shared_bytes: 2.4 * 2 ** 30, ram_total_bytes: 16 * 2 ** 30, ram_used_bytes: (9 + 2 * Math.sin(t / 9)) * 2 ** 30, temperatures: [{ label: "Placa / CPU (TZ01)", celsius: 62 + 8 * Math.sin(t / 6) }], game: null, battery: { plugged_in: true, percent: 100 } }); }, 1000); }
  if (typeof COMANDOS !== "undefined") COMANDOS.push(["Monitor de CPU, RAM, GPU y temperatura", () => ir("monitor")]);

  /* ---------- Optimizar para mi PC + reescalado por juego ---------- */
  const ICONO = { ok: "✓", mejorable: "⚠", info: "ℹ" };
  async function analizarPC() {
    const caja = $("#optLista");
    if (!TAURI) { caja.innerHTML = '<p class="ayuda">Abre REX con «npm run dev» para revisar tu PC.</p>'; return; }
    caja.innerHTML = '<div class="esqueleto" style="width:60%"></div><div class="esqueleto"></div><div class="esqueleto" style="width:80%"></div>';
    try {
      const [a, eq] = await Promise.all([invoke("pc_analizar"), invoke("equipo_energia").catch(() => null)]);
      // Si la tarjeta del equipo ya avisa del módulo único, no se repite en la lista.
      if (pintarEquipo(eq)) a.revisiones = a.revisiones.filter(r => r.titulo !== "Tu RAM va en un solo módulo");
      const g = a.gpus.map(x => x.nombre).join(" + ") || "Gráfica desconocida";
      $("#optEquipo").textContent = `${g} · ${a.ram_gb.toFixed(0)} GB de RAM${a.enchufado == null ? "" : a.enchufado ? " · enchufado" : " · con batería"}`;
      const auto = a.revisiones.filter(r => r.accion).map(r => r.accion);
      caja.innerHTML = a.revisiones.map(r => `<div class="opt-fila ${r.estado}"><span class="ico">${ICONO[r.estado]}</span>
        <div><b>${esc(r.titulo)}</b><small>${esc(r.detalle)}</small></div>
        ${r.ajuste ? `<button class="boton sec mini2" data-ajuste="${r.ajuste}">Abrir ajuste</button>` : ""}</div>`).join("");
      $$("#optLista [data-ajuste]").forEach(b => (b.onclick = () => invoke("abrir_ajuste", { uri: b.dataset.ajuste }).catch(e => aviso(String(e), "var(--bad)"))));
      $("#optAplicar").hidden = !auto.length; $("#optAplicar").dataset.acc = auto.join(",");
      $("#optAplicar").textContent = `⚡ Optimizar ahora (${auto.length} ${auto.length === 1 ? "cambio" : "cambios"})`;
      $("#optDeshacer").hidden = !a.hay_cambios_para_deshacer;
      $("#optTec").innerHTML = a.tecnologias.map(t => `<div class="opt-tec ${t.disponible ? "" : "no"}"><b>${t.disponible ? "✓" : "✗"} ${esc(t.nombre)}</b><small>${esc(t.que_hace)}</small><small class="como">${esc(t.como)}</small></div>`).join("");
      window.RexReescalado?.pintar($("#optHerr"), a.gpus);
    } catch (e) { caja.innerHTML = `<p class="ayuda">No pude revisar el equipo: ${esc(e)}</p>`; }
  }
  $("#optRevisar").onclick = analizarPC;
  // Tarjeta «Tu equipo»: cómo reparte REX la energía según sea APU o gráfica dedicada.
  // Devuelve true si la tarjeta ya dice que la RAM va en un solo módulo.
  function pintarEquipo(eq) {
    const t = $("#equipoEnergia");
    t.hidden = !eq?.tipo;
    if (t.hidden) return false;
    const apu = eq.tipo === "apu", calor = !apu && eq.portatil && eq.fps_listo, unSolo = eq.modulos === 1;
    const titulo = apu ? "Tu procesador y tu gráfica comparten energía y RAM" : calor ? "Tu procesador y tu gráfica comparten el calor" : "Tu gráfica tiene su propia energía y memoria";
    const frase = apu || calor ? "En Extremo, REX prueba durante la partida cómo repartir la energía, mide los FPS y se queda con lo que da más. Al cerrar el juego todo vuelve." : "En Extremo, el procesador y la gráfica van a tope los dos.";
    const datos = [eq.procesador, ...eq.graficas.map(g => g.nombre), `${eq.ram_gb.toFixed(0)} GB RAM${eq.modulos ? ` (${eq.modulos}×${eq.mhz ? ` · ${eq.mhz} MT/s` : ""})` : ""}`];
    t.innerHTML = `<h2>${titulo}</h2><p class="ayuda">${esc(datos.filter(Boolean).join(" · "))}</p><p>${frase}</p>
      ${apu && unSolo ? '<p class="ayuda">⚠ Tu RAM va en un solo módulo: añadir otro igual es lo que más sube los FPS con gráfica integrada.</p>' : ""}
      ${(apu || eq.portatil) && eq.repartos.map(r => `<div class="opt-fila ok"><span class="ico">✓</span><div><b>${esc(r.juego)}</b><small>${r.nivel ? `${r.antes.toFixed(0)} → ${r.ahora.toFixed(0)} FPS (+${((r.ahora / r.antes - 1) * 100).toFixed(0)} %)` : "<span>ya iba lo mejor posible</span>"}</small></div></div>`).join("") || ""}
      ${eq.fps_listo || !(apu || eq.portatil) ? "" : '<div class="botones" style="margin-top:12px"><button class="boton sec">Medir FPS para afinar</button></div>'}`;
    const b = t.querySelector("button");
    if (b) b.onclick = async () => {
      b.disabled = true;
      try { await invoke("monitor_fps_preparar"); aviso("Listo: REX ya puede medir FPS."); analizarPC(); }
      catch (e) { aviso(String(e), "var(--bad)"); b.disabled = false; }
    };
    return apu && unSolo;
  }
  $("#optAplicar").onclick = async () => {
    $("#optAplicar").disabled = true;
    try { const h = await invoke("pc_optimizar", { acciones: $("#optAplicar").dataset.acc.split(",") }); h.forEach(x => aviso("✓ " + x)); app?.avisar("PC optimizado", { tipo: "ok", detalle: `${h.length} cambio(s)`, dicho: "Listo, dejé tu PC listo para jugar." }); }
    catch (e) { aviso(String(e), "var(--bad)"); }
    $("#optAplicar").disabled = false; analizarPC();
  };
  // CAZU v0.36: liberar RAM y cerrar las demás apps (modo_juego.rs).
  $("#optRam").onclick = async () => { const b = $("#optRam"); b.disabled = true; try { aviso("✓ " + await invoke("ram_liberar")); } catch (e) { aviso(String(e), "var(--bad)"); } b.disabled = false; };
  $("#optCerrar").onclick = () => window.cerrarOtrasApps?.("¿Cierro estas apps para que tus juegos tengan toda la potencia?");
  $("#optDeshacer").onclick = async () => {
    if (!await confirm("¿Volver los ajustes de Windows a como estaban antes de optimizar?")) return;
    try { (await invoke("pc_deshacer")).forEach(x => aviso("↺ " + x)); } catch (e) { aviso(String(e), "var(--bad)"); }
    analizarPC();
  };
  let pcRevisado = false;
  const irOpt = window.ir;
  window.ir = pag => { irOpt(pag); if (pag === "monitor" && !pcRevisado) { pcRevisado = true; analizarPC(); } };
  $$(".nav-item").forEach(b => (b.onclick = () => ir(b.dataset.pag)));
  if (typeof COMANDOS !== "undefined") COMANDOS.push(["Optimizar para mi PC", () => { ir("monitor"); setTimeout(() => $("#optRevisar").scrollIntoView({ behavior: "smooth" }), 300); }]);

  /* En la ficha de cada juego: qué reescalado usar, OptiScaler y Magpie. */
  async function pintarReescalado(j) {
    const c = $("#detReescalado"); if (!c) return;
    if (!TAURI || !j.exe) { c.hidden = true; return; }
    c.hidden = false; c.innerHTML = '<div class="esqueleto" style="width:70%"></div>';
    try {
      const [r, h] = await Promise.all([invoke("juego_reescalado", { exe: j.exe }), invoke("herramientas_estado")]);
      c.innerHTML = `<b>🔍 Reescalado</b> <small class="ayuda">${esc(r.api.join(", ") || "API gráfica no detectada")}${r.trae.length ? " · trae " + esc(r.trae.join(", ")) : ""}</small>
        <p class="ayuda" style="margin:6px 0">${esc(r.recomendacion)}</p>
        <div class="botones" style="flex-wrap:wrap;gap:6px">
          ${r.optiscaler ? `<button class="boton sec mini2" id="rsQuitar">Quitar OptiScaler</button><small class="ayuda">Instalado como ${esc(r.optiscaler)} · menú con la tecla Inicio</small>`
            : r.se_puede_optiscaler ? `<button class="boton mini2" id="rsOpti">⚡ Inyectar FSR 3.1 (OptiScaler)</button>` : ""}
          <button class="boton sec mini2" id="rsMagpie">${h.magpie ? "🖥 Abrir Magpie" : "🖥 Conseguir Magpie"}</button>
          ${h.lossless ? `<button class="boton sec mini2" id="rsLossless">Abrir Lossless Scaling</button>` : ""}
        </div><div class="barra-descarga" id="rsBarra" hidden><i></i></div>`;
      $("#rsOpti") && ($("#rsOpti").onclick = async () => {
        if (!await confirm("REX descargará OptiScaler (unos 70 MB, programa libre GPL) y lo pondrá junto al .exe del juego. Lo que ya existía se guarda y puedes quitarlo con un botón.\n\nSolo para juegos de un jugador sin anti-trampas. ¿Seguir?")) return;
        $("#rsOpti").disabled = true; $("#rsBarra").hidden = false;
        try { const m = await invoke("optiscaler_instalar", { exe: j.exe }); aviso("✓ " + m); app?.avisar("FSR inyectado", { tipo: "ok", detalle: j.nombre, voz: false }); }
        catch (e) { aviso(String(e), "var(--bad)"); }
        pintarReescalado(j);
      });
      $("#rsQuitar") && ($("#rsQuitar").onclick = async () => { try { aviso("↺ " + await invoke("optiscaler_quitar", { exe: j.exe })); } catch (e) { aviso(String(e), "var(--bad)"); } pintarReescalado(j); });
      $("#rsMagpie").onclick = () => h.magpie ? invoke("herramienta_abrir", { cual: "magpie" }).then(() => aviso("Magpie abierto. Si lo marcas abajo en «Tecnologías», REX lo activa solo al jugar")).catch(e => aviso(String(e), "var(--bad)"))
        : RexReescalado.elegir("magpie", j).then(ok => ok && pintarReescalado(j));
      $("#rsLossless") && ($("#rsLossless").onclick = () => invoke("herramienta_abrir", { cual: "lossless" }).catch(e => aviso(String(e), "var(--bad)")));
    } catch (e) { c.innerHTML = `<small class="ayuda">${esc(e)}</small>`; }
  }
  if (TAURI) TAURI.event.listen("optiscaler-descarga", e => { const d = e.payload, b = $("#rsBarra i"); if (b && d.total) { b.style.width = (100 * d.hechos / d.total).toFixed(0) + "%"; const o = $("#rsOpti"); if (o) o.textContent = d.fase === "bajando" ? `Descargando… ${Math.floor(100 * d.hechos / d.total)} %${RexTiempo.falta("opti", d.hechos, d.total)}` : "Instalando…"; } });
  /* Menú de trucos en vivo (Insert) en la ficha del juego. */
  const teclaMenu = () => window.RexEscritorio?.tecla("at.modMenu") || "Insert";
  async function pintarMenuVivo(j) {
    const c = $("#detMenuVivo"); if (!c) return;
    if (!TAURI || !j.carpeta) { c.hidden = true; return; }
    try {
      const e = await invoke("modmenu_estado", { carpeta: j.carpeta });
      const externo = `<button class="boton sec mini2" id="mvExterno" title="Ventana encima del juego; busca y cambia números en su memoria">🧠 Menú externo por memoria</button>`;
      if (!e.motor) {
        c.hidden = false;
        c.innerHTML = `<b>🎮 Menú de trucos</b> <small class="ayuda">externo · se muestra y oculta con <kbd>${teclaMenu()}</kbd></small>
          <p class="ayuda" style="margin:6px 0">Para ${esc(j.motor || "este juego")} REX usa un menú aparte, encima del juego: buscas un número que ves (dinero, vida) y lo cambias o lo congelas. No toca los archivos del juego. Ponlo en ventana o sin bordes.</p>${externo}`;
        $("#mvExterno").onclick = abrirTrucosMemoria;
        return;
      }
      c.hidden = false;
      c.innerHTML = `<b>🎮 Menú de trucos en vivo</b> <small class="ayuda">${e.instalado ? "instalado · dentro del juego pulsa <kbd>${teclaMenu()}</kbd>" : "se abre con <kbd>${teclaMenu()}</kbd> dentro del juego"}</small>
        <p class="ayuda" style="margin:6px 0">${esc(e.explica)}</p>
        <button class="boton ${e.instalado ? "sec" : ""} mini2" id="mvBoton">${e.instalado ? "Quitar menú" : "⚡ Instalar menú"}</button> ${externo}
        ${e.recordar == null ? "" : `<label class="ayuda" style="display:flex;gap:6px;align-items:center;margin-top:6px" title="Velocidad, atravesar paredes y combates: lo que dejes puesto en el menú"><input type="checkbox" id="mvRecordar" ${e.recordar ? "checked" : ""}> 📌 Poner mis cheats solos al jugar</label>`}`;
      $("#mvExterno").onclick = abrirTrucosMemoria;
      $("#mvRecordar") && ($("#mvRecordar").onchange = async ev => {
        try { aviso("✓ " + await invoke("modmenu_recordar", { carpeta: j.carpeta, recordar: ev.target.checked })); }
        catch (x) { ev.target.checked = !ev.target.checked; aviso(String(x), "var(--bad)"); }
      });
      $("#mvBoton").onclick = async () => {
        if (!e.instalado && (!await confirm("¿Instalar el menú de trucos de REX?\n\nREX añadirá su menú como un archivo aparte dentro del juego. Puedes quitarlo con un botón y el juego queda como estaba.") || !await RexDialogo.juegoCerrado(j.carpeta))) return;
        try { aviso((e.instalado ? "↺ " : "✓ ") + await invoke(e.instalado ? "modmenu_quitar" : "modmenu_instalar", { carpeta: j.carpeta })); if (!e.instalado) aviso(`🎮 Listo. Abre el juego y pulsa ${teclaMenu()} para abrir el menú de trucos.`); }
        catch (x) { aviso(String(x), "var(--bad)"); }
        pintarMenuVivo(j);
      };
    } catch { c.hidden = true; }
  }
  /* Tecnologías elegidas para cada juego y portada propia. */
  const TEC = [
    ["magpie", "Magpie", "Pantalla completa nítida para juegos en ventana, 2D y RPG Maker", "todas"],
    ["lossless", "Lossless Scaling", "Reescalado y cuadros generados en cualquier juego (de pago en Steam)", "todas"],
    ["optiscaler", "FSR 3.1 (OptiScaler)", "Cambia DLSS/XeSS por FSR 3.1 y añade cuadros generados en juegos DX11/DX12 que los traen", "todas"],
    ["rsr", "Radeon Super Resolution", "Reescala cualquier juego en pantalla completa", "amd"],
    ["afmf", "AMD Fluid Motion Frames", "Cuadros generados en juegos DX11/DX12 (mejor con 50–60 FPS de base)", "amd"],
    ["hypr", "HYPR-RX", "Un clic: RSR, AFMF, Anti-Lag y Boost juntos", "amd"],
    ["antilag", "Radeon Anti-Lag", "Menos retraso entre tu mando y la pantalla", "amd"],
    ["chill", "Radeon Chill", "Limita los FPS: menos calor y ritmo más estable en portátiles", "amd"],
    ["unity_900", "Unity a 1600×900", "Más FPS si te frena la gráfica, sin perder mucha nitidez. Algunos juegos ponen su propia resolución y no hacen caso.", "unity"],
    ["unity_720", "Unity a 1280×720", "Es lo que más FPS da si te frena la gráfica. Se ve menos nítido. Algunos juegos ponen su propia resolución y no hacen caso.", "unity"],
  ];
  /* Ventana del juego: centrada, pantalla completa o estirada (ventana_juego.rs, solo Windows). */
  const EN_WINDOWS = /Windows/i.test(navigator.userAgent);
  const VENTANA = [
    ["normal", "Como la abre el juego", "REX no toca su ventana."],
    ["centro", "Centrada", "Pone la ventana en el centro de la pantalla, con su tamaño."],
    ["llena", "Pantalla completa", "Sin bordes y sin deformar la imagen: si no tiene la forma de tu pantalla, van franjas negras a los lados."],
    ["estirada", "Estirada", "Llena toda la pantalla aunque la imagen se ensanche."],
  ];
  function pintarVentana(j) {
    const c = $("#detVentana"); if (!c || !EN_WINDOWS) return;
    const otras = (j.tecnologias || []).filter(t => !t.startsWith("ventana_"));
    const propia = (j.tecnologias || []).find(t => t.startsWith("ventana_"))?.slice(8) || "";
    const escala = otras.find(t => t === "magpie" || t === "lossless");
    const general = VENTANA.find(v => v[0] === aj("jg.ventana", "normal")) || VENTANA[0];
    const chip = (id, n, d, no) => `<button class="tec-chip ${id === propia ? "on" : ""}" data-ven="${id}" aria-pressed="${id === propia}" ${no ? "disabled" : ""} title="${esc(d)}">${esc(n)}</button>`;
    const elegida = VENTANA.find(v => v[0] === propia) || general;
    c.hidden = false;
    c.innerHTML = `<b>🖥 Ventana del juego</b> <small class="ayuda">cambia al momento, también con el juego abierto</small>
      <div class="tec-lista">${chip("", "Igual que en Ajustes", "Usa lo que elegiste para todos los juegos en Ajustes > Juegos.")}${VENTANA.map(([id, n, d]) => chip(id, n, d, escala && (id === "llena" || id === "estirada"))).join("")}</div>
      <p class="ayuda" style="margin-top:6px"><span>${esc(elegida[2])}</span> <span>${escala ? "Este juego usa Magpie o Lossless Scaling: ellos ponen la pantalla completa y necesitan el juego en ventana." : "Mientras juegas, Ctrl+Alt+Enter quita y pone la pantalla completa."}</span></p>`;
    $$("#detVentana [data-ven]").forEach(b => (b.onclick = () => editarJuego(j.id, { tecnologias: b.dataset.ven ? [...otras, "ventana_" + b.dataset.ven] : otras })));
  }
  TAURI?.event?.listen?.("ventana-aviso", e => aviso(`Ventana del juego: ${e.payload}`, "var(--bad)"));
  let esAmd = null;
  async function pintarTecnologias(j) {
    const c = $("#detTec"); if (!c) return;
    if (esAmd === null && TAURI) { try { esAmd = (await invoke("pc_analizar")).gpus.some(g => g.fabricante === "amd"); } catch { esAmd = false; } }
    const activas = new Set(j.tecnologias || []);
    c.hidden = false;
    c.innerHTML = `<b>⚙ Tecnologías para este juego</b> <small class="ayuda">se aplican al pulsar Jugar</small>
      <div class="tec-lista">${TEC.filter(t => t[3] !== "unity" || String(j.motor || "").startsWith("Unity")).map(([id, n, d, req]) => { const ok = req !== "amd" || esAmd !== false;
        return `<button class="tec-chip ${activas.has(id) ? "on" : ""}" data-tec="${id}" ${ok ? "" : "disabled"} title="${esc(ok ? d : "Necesita una gráfica AMD")}"><span>${activas.has(id) ? "✓" : "+"}</span>${esc(n)}</button>`; }).join("")}</div>
      <p class="ayuda" style="margin-top:6px">REX abre Magpie y lo activa solo sobre el juego (ponlo en ventana); Lossless Scaling lo abre y tú pulsas su atajo; las de AMD se activan en Adrenalin (Alt+R) y REX te lo recuerda al jugar. Si el juego tiene el menú de trucos, las verás también allí con Insert.</p>`;
    $$("#detTec [data-tec]").forEach(b => (b.onclick = async () => {
      const t = b.dataset.tec;
      if (!activas.has(t)) {
        b.disabled = true; const ok = await RexReescalado.elegir(t, j).catch(() => false); b.disabled = false;
        if (!ok) return;
        // Los dos escalan la misma ventana: solo uno a la vez.
        if (t === "magpie") activas.delete("lossless"); if (t === "lossless") activas.delete("magpie");
        if (t === "unity_900") activas.delete("unity_720"); if (t === "unity_720") activas.delete("unity_900");
      }
      activas.has(t) ? activas.delete(t) : activas.add(t);
      editarJuego(j.id, { tecnologias: [...activas] });
    }));
  }
  function elegirPortada(j) {
    const inp = document.createElement("input"); inp.type = "file"; inp.accept = "image/png,image/jpeg,image/webp,image/gif";
    inp.onchange = () => {
      const f = inp.files[0]; if (!f) return;
      if (f.size > 8 * 1024 * 1024) return aviso("La imagen pesa más de 8 MB; elige una más ligera", "var(--bad)");
      const r = new FileReader(); r.onload = () => editarJuego(j.id, { portada: r.result }).then(() => aviso("✓ Portada cambiada")); r.readAsDataURL(f);
    };
    inp.click();
  }
  function botonesPortada(j) {
    let b = $("#detPortadaBtns");
    if (!b) { b = document.createElement("div"); b.id = "detPortadaBtns"; b.className = "portada-btns"; $("#detPortada").after(b); }
    b.innerHTML = `<button class="boton sec mini2" id="ptCambiar">🖼 Cambiar portada</button>${j.portada_propia ? '<button class="boton sec mini2" id="ptAuto">↺ La del juego</button>' : ""}`;
    $("#ptCambiar").onclick = () => elegirPortada(j);
    $("#ptAuto") && ($("#ptAuto").onclick = () => editarJuego(j.id, { portada: "" }));
  }
  /* Ajustes completos (12 secciones), por perfil. */
  const sinPerfil = {}; // lo que se cambia antes de saber de quién es la sesión
  function alCambiarAjuste(k, val) {
    if (!app && k[0] !== "_") sinPerfil[k] = val;
    window.RexEscritorio?.cambio(k, val);
    window.RexVivos?.cambio(k, val);
    window.RexFluido?.cambio(k);
    if (k.startsWith("ini.") || k[0] === "_") window.RexParaTi?.pintar();
    if (k[0] === "_") { // sección restablecida o ajustes importados: avisar lo que vive fuera del catálogo
      const v = panelAjustes?.valores(); if (v) for (const x of ["son.activos", "rend.calidad", "rend.fps", "jg.ventana", ...(k === "_seccion" && val !== "fondo" ? [] : ["fondo.id"])]) alCambiarAjuste(x, v[x]);
    }
    if (k === "son.activos" && window.RexSonidos) { RexSonidos.activo = !!val; PREF.sonidos = !!val; guardarPref(); }
    else if (k === "jg.ventana") { if (TAURI && EN_WINDOWS) invoke("ventana_general", { modo: "ventana_" + val }).catch(e => aviso(String(e), "var(--bad)")); }
    else if (k === "son.volumen" && window.RexSonidos) RexSonidos.volumen = val / 100;
    else if (k === "jg.orden") { const b = $(`#bibOrden button[data-o="${val}"]`); if (b) b.click(); else { orden = val; pintarBiblioteca(); } }
    else if (k === "rend.calidad" || k === "rend.fps") {
      PREF[k === "rend.fps" ? "fondoFps" : "fondoCal"] = k === "rend.fps" ? +val : val; guardarPref();
      $("#fondoCalidad").value = PREF.fondoCal; $("#fondoFps").value = String(PREF.fondoFps);
      if (app?.perfil) { app.perfil.prefs[k === "rend.fps" ? "fps" : "calidad"] = k === "rend.fps" ? +val : val; app.guardar(); }
    }
    else if (k === "fondo.id") { if (val !== "imagen") elegirFondo(val || "estilo"); window.pintarPildora?.(); }
    else if (k === "tr.proveedor") { elegirProv(val); panelAjustes?.mostrar("tr.lote", +$("#lote").value); }
    else if (k === "tr.lote") { $("#lote").value = val; $("#lote").dispatchEvent(new Event("input")); }
    else if (k === "masc.activa") { PREF.mascota = !!val; guardarPref(); aplicarPref(); }
    else if (k === "masc.personaje" && val) { PREF.mascotaTipo = val; guardarPref(); mochi?.setPersonaje(val); $("#mascotaSel").value = val; pintarEstilo(); }
    else if (k.startsWith("masc.") || k[0] === "_") { ajustarMascota(); if (k !== "masc.tamano") window.RexCasita?.estilo(); } // «_» = sección restablecida o ajustes importados
    else if (k === "not.duracion") { PREF.avisosSeg = +val; guardarPref(); }
    else if (k === "not.sonido") { PREF.avisosSonido = !!val; guardarPref(); if (val) RexSonidos?.aviso?.(); }
    else if (k === "not.posicion") { PREF.avisosPos = { sd: "arriba-der", ic: "abajo-centro", ii: "abajo-izq" }[val] || "abajo-der"; guardarPref(); document.body.dataset.avisos = PREF.avisosPos; aviso("Aquí saldrán los avisos"); }
    else if (k === "tr.idioma") { const s = $("#trDestino"); s.value = val; s.dispatchEvent(new Event("change")); }
    else if ((k === "voz.avisos" || k === "voz.pais") && app?.perfil) { app.perfil.prefs[k === "voz.avisos" ? "avisos" : "modismos"] = !!val; app.guardar(); }
    else if (k.startsWith("voz.") && app?.perfil) { const c = k.slice(4); app.perfil.prefs.voz = Object.assign({}, app.perfil.prefs.voz, { [c]: val }); app.guardar(); }
  }
  // Cambiar ajustes desde fuera del panel: modo (menú junto al reloj) o claves sueltas (menú de la mascota).
  const esperarPanel = async () => { while (montandoAjustes) await new Promise(r => setTimeout(r, 20)); }; // el panel ya leyó: que no pise el cambio
  window.RexAjustar = async nuevos => {
    await esperarPanel();
    if (panelAjustes?.el.isConnected) return Object.entries(nuevos).forEach(([k, x]) => panelAjustes.poner(k, x));
    (await RexAjustes.cambiar(nuevos, app?.perfil?.id, { fondo, fijos: { "fondo.id": idAjuste() } })).forEach(k => alCambiarAjuste(k, nuevos[k]));
  };
  window.RexModo = async m => {
    if (!window.RexAjustes) return;
    await esperarPanel();
    if (panelAjustes?.el.isConnected) return panelAjustes.poner("ui.modo", m);
    const cambian = await RexAjustes.modo(m, app?.perfil?.id, { fondo, fijos: { "fondo.id": idAjuste() } }); // el fondo puede haber cambiado fuera de Ajustes
    cambian.forEach(k => alCambiarAjuste(k, RexAjustes.v[k]));
  };
  async function iniciarAjustes() {
    if (!window.RexAjustes) return;
    try { const v = await RexAjustes.cargar(app?.perfil?.id); v["fondo.id"] = idAjuste(); RexAjustes.aplicar(v, { fondo }); ajustarMascota(); window.RexEscritorio?.iniciar(v); alCambiarAjuste("jg.ventana", v["jg.ventana"] || "normal"); } catch (e) { console.warn("ajustes", e); }
    try { await window.RexPortadas?.iniciar(); } catch (e) {}
  }
  // Ajustes «Ordenar biblioteca por» y «Al abrir REX, ir a» (mejorador v0.36).
  function aj(k, d) { return window.RexAjustes?.v && k in RexAjustes.v ? RexAjustes.v[k] : d; }
  function alArrancar() {
    const o = aj("jg.orden", "reciente"), b = $(`#bibOrden button[data-o="${o}"]`);
    if (b) b.click(); else { orden = o; pintarBiblioteca(); }
    const a = aj("ini.abrirEn", "inicio"); if (a === "inicio" || a === "donde") return; // «donde lo dejé» lo hace rex-ajustes-clasico.js
    ir("biblioteca");
    if (a === "ultimo") { let n = 0; const abrir = () => { const u = JUEGOS.slice().sort((x, y) => (y.ultima_vez || 0) - (x.ultima_vez || 0))[0]; if (u) abrirDetalle(u.id); else if (++n < 10) setTimeout(abrir, 500); }; abrir(); }
  }
  // Tarjeta «Qué hay en esta versión» de Inicio: las notas reales de la versión instalada (antes era una lista fija).
  async function novedadesInicio() {
    const ul = $("#iniNovLista"); if (!ul) return;
    $("#iniNovVer").onclick = () => window.RexActualizaciones?.abrir();
    if (!TAURI) return;
    try {
      const r = await invoke("actualizacion_lista"), v = (r.versiones || []).find(x => x.es_actual);
      const lineas = (v?.notas || "").split("\n").map(l => l.trim()).filter(l => /^[-*•]\s+/.test(l)).slice(0, 5).map(l => l.replace(/^[-*•]\s+/, "").replace(/\*\*|`/g, ""));
      if (lineas.length) ul.innerHTML = lineas.map(l => `<li>${esc(l)}</li>`).join("");
      if (v?.mas_nueva === false && (r.versiones || []).some(x => x.mas_nueva)) ul.insertAdjacentHTML("afterbegin", `<li><b>Hay una versión más nueva.</b> Pulsa «Ver todas».</li>`);
    } catch (e) { /* sin internet: queda el texto de ayuda */ }
  }
  /* ---------- Ajustes: el panel de módulos vive dentro de su página ---------- */
  let panelAjustes = null, montandoAjustes = false, moduloPedido = null;
  const idAjuste = () => (PREF.escena === "estilo" ? "" : PREF.escena === "propio" ? "imagen" : PREF.escena);
  const enAjustes = () => $("#pag-ajustes").classList.contains("visible");
  // Estos también se cambian en otras pantallas: mostrar lo que hay de verdad.
  function alDia(v) {
    const p = app?.perfil?.prefs, m = $("#trDestino").value;
    if (p) { v["voz.avisos"] = !!p.avisos; v["voz.pais"] = !!p.modismos; }
    if (RexAjustes.catalogo.find(a => a.k === "tr.idioma").ops.some(x => x[0] === m)) v["tr.idioma"] = m;
    Object.assign(v, { "fondo.id": idAjuste(), "tr.proveedor": prov, "tr.lote": +$("#lote").value, "son.activos": !!PREF.sonidos, "masc.activa": !!PREF.mascota, "masc.personaje": PREF.mascotaTipo || "gato" });
    return v;
  }
  async function entrarAjustes() {
    if (!window.RexAjustes || montandoAjustes) return;
    if (panelAjustes) { panelAjustes.ir(moduloPedido); moduloPedido = null; return; }
    montandoAjustes = true;
    try {
      const valores = alDia(await RexAjustes.cargar(app?.perfil?.id));
      if (enAjustes()) panelAjustes = RexAjustes.montar($("#ajPanel"), { embebido: true, valores, categoria: moduloPedido, perfilId: app?.perfil?.id, fondo, version: VERSION, alCambiar: alCambiarAjuste, acciones: { fondoImagen: () => $("#fondoImagen").click() } });
      moduloPedido = null;
    } catch (e) { aviso?.("No pude abrir los ajustes: " + e); }
    montandoAjustes = false;
  }
  function salirAjustes() { panelAjustes?.cerrar(); panelAjustes = null; }
  window.RexAjustesPagina = { entrar: entrarAjustes, salir: salirAjustes, pedir: id => (moduloPedido = id), fondo: () => panelAjustes?.mostrar("fondo.id", idAjuste()) };
  function abrirAjustes() { if (enAjustes()) entrarAjustes(); else ir("ajustes"); }
  $("#ajustesTodos")?.addEventListener("click", abrirAjustes);
  if (enAjustes()) entrarAjustes();
  addEventListener("keydown", e => { if (window.RexEscritorio ? RexEscritorio.es(e, "at.ajustes") : e.ctrlKey && e.key === ",") { e.preventDefault(); abrirAjustes(); } });

  /* Inicio nuevo: saludo con avatar, «Seguir jugando» y recientes. */
  let inicioVivo = null;
  function datosInicio() {
    const js = (typeof JUEGOS !== "undefined" ? JUEGOS : []).slice().sort((a, b) => (b.ultima_vez || 0) - (a.ultima_vez || 0));
    const forma = j => j && { id: j.id, nombre: j.nombre, motor: j.motor, portada: j.portada, ultimaVez: j.ultima_vez ? j.ultima_vez * 1000 : null };
    const p = app?.perfil, u = js.find(j => j.ultima_vez) || js[0], s = u && window.RexSigue?.de(u);
    return {
      sigue: s && s.id !== "jugar" ? { id: s.id, juego: u.id, t: window.RexIdioma?.t(s.t) || s.t } : null,
      perfil: p ? { nombre: p.nombre, color: p.color || "#8b5cf6" } : undefined,
      ultimoJuego: forma(js.find(j => j.ultima_vez) || js[0]),
      recientes: js.slice(0, 8).map(forma),
      acciones: {
        seguir: j => j && jugar(j.id),
        sigue: j => { const x = j && JUEGOS.find(y => y.id === j.id); if (x) RexSigue.de(x).f?.(); },
        traducir: j => (j ? traducirJuego(j.carpeta) : ir("traducir")),
        cheats: j => (j ? cheatsJuego(j.carpeta) : ir("guardados")),
        abrir: j => (j ? abrirDetalle(j.id) : ir("motores")),
      },
    };
  }
  /* Dos diseños: «clasico» (el de siempre) y «nuevo» (el del diseñador). Se guarda por perfil. */
  const diseno = () => app?.perfil?.prefs?.diseno || PREF.diseno || "nuevo";
  function aplicarDiseno() {
    const d = diseno(), nuevo = d === "nuevo";
    document.body.classList.toggle("diseno-nuevo", nuevo);
    document.body.classList.toggle("diseno-clasico", !nuevo);
    $$("#disenos [data-diseno]").forEach(b => b.classList.toggle("activo", b.dataset.diseno === d));
    const el = $("#rexInicio");
    const viejo = ["#pag-inicio .cabecera-inicio", "#pag-inicio .heroe"].map(q => document.querySelector(q));
    if (nuevo && el && window.RexInicio) {
      viejo.forEach(x => { if (x) x.hidden = true; });
      el.hidden = false;
      if (!inicioVivo) inicioVivo = RexInicio.montar(el, datosInicio()); else inicioVivo.actualizar(datosInicio());
      if (window.RexBotones && !aplicarDiseno.botones) { aplicarDiseno.botones = 1; RexBotones.activar?.(document.body); }
    } else {
      viejo.forEach(x => { if (x) x.hidden = false; });
      if (el) el.hidden = true;
    }
  }
  $$("#disenos [data-diseno]").forEach(b => b.addEventListener("click", () => {
    PREF.diseno = b.dataset.diseno; guardarPref();
    if (app?.perfil) { app.perfil.prefs.diseno = b.dataset.diseno; app.guardar(); }
    aplicarDiseno(); aviso?.(b.dataset.diseno === "nuevo" ? "✨ Diseño nuevo activado" : "🧩 Diseño clásico activado");
  }));
  function montarInicio() { aplicarDiseno(); }
  const pintarInicioViejo = window.pintarInicio;
  if (pintarInicioViejo) window.pintarInicio = (...a) => { pintarInicioViejo(...a); if (diseno() === "nuevo") inicioVivo?.actualizar(datosInicio()); };
  // Transición suave entre pantallas.
  if (window.RexTransicion) { const irT = window.ir; window.ir = (pag, ...r) => (diseno() === "nuevo" ? RexTransicion.cambiar(() => irT(pag, ...r)) : irT(pag, ...r)); $$(".nav-item").forEach(b => (b.onclick = () => ir(b.dataset.pag))); }
  // Recordar la pantalla abierta: si la ventana se recarga, vuelve ahí y no al Inicio.
  { const irG = window.ir; window.ir = (pag, ...r) => { sessionStorage.setItem("rex-pagina", pag); return irG(pag, ...r); }; $$(".nav-item").forEach(b => (b.onclick = () => ir(b.dataset.pag))); $$("[data-ir]").forEach(b => (b.onclick = () => ir(b.dataset.ir))); }
  // Los errores se ven en pantalla en vez de quedar escondidos.
  addEventListener("error", e => aviso?.("⚠ " + (e.message || "Error inesperado"), "var(--bad)"));
  addEventListener("unhandledrejection", e => aviso?.("⚠ " + String(e.reason?.message || e.reason || "Error inesperado"), "var(--bad)"));

  /* Menú de trucos externo por memoria (Unity IL2CPP, Unreal y cualquier juego sin menú propio). */
  async function abrirTrucosMemoria() {
    if (!TAURI) return aviso?.("Solo funciona en la app de REX");
    try { await invoke("menu_flotante", { mostrar: true }); aviso?.(`🎮 Menú de trucos abierto. Elige el juego y pulsa Conectar. ${teclaMenu()} lo muestra u oculta encima del juego.`); } catch (e) { aviso?.("No pude abrir el menú de trucos: " + e); }
  }
  window.abrirTrucosMemoria = abrirTrucosMemoria;

  const detViejo = window.abrirDetalle;
  window.abrirDetalle = id => { detViejo(id); const j = JUEGOS.find(x => x.id === id); if (j) { botonesPortada(j); pintarVentana(j); pintarTecnologias(j); pintarReescalado(j); pintarMenuVivo(j); } };

  /* ---------- voz de REX (Kokoro, sin internet) ---------- */
  let vozLista = false, sonando = null;
  async function estadoVoz() {
    if (!TAURI) { $("#vozEstado").textContent = "Disponible al abrir REX con «npm run dev»."; return; }
    const e = await invoke("voz_estado").catch(() => null); if (!e) return;
    vozLista = e.lista;
    $("#vozBajar").hidden = e.lista; $("#vozBajar").disabled = e.descargando;
    $("#vozEstado").textContent = e.lista ? "Lista. Habla sin internet; la primera frase tarda unos segundos y luego va rápido." : e.descargando ? "Descargando…" : "Voz natural que funciona sin internet. Hay que descargarla una vez (unos 350 MB).";
  }
  async function motorVoz(texto, cfg) {
    if (cfg.motor !== "kokoro" || !vozLista) throw new Error("voz de REX no disponible");
    const datos = await invoke("voz_decir", { texto, sid: 29, velocidad: 0.95 * (cfg.velocidad || 1) });
    const url = URL.createObjectURL(new Blob([datos], { type: "audio/wav" }));
    sonando?.pause();
    const a = sonando = new Audio(url); a.volume = Math.max(0, Math.min(1, cfg.volumen ?? 1));
    await a.play();
    await new Promise(r => { a.onended = a.onpause = r; });
    URL.revokeObjectURL(url);
  }
  $("#vozBajar").onclick = async () => {
    $("#vozBajar").disabled = true; $("#vozBarra").hidden = false; $("#vozEstado").textContent = "Descargando la voz…";
    try { await invoke("voz_descargar"); aviso("🔊 Voz de REX lista"); await estadoVoz(); app?.decir("Listo. Ahora hablo con mi propia voz."); }
    catch (e) { aviso(String(e), "var(--bad)"); $("#vozBajar").disabled = false; }
    $("#vozBarra").hidden = true;
  };
  $("#vozProbar").onclick = () => app ? app.decir(`Hola${app.perfil ? ", " + app.perfil.nombre : ""}. Así suena la voz de REX.`) : null;
  if (TAURI) TAURI.event.listen("voz-descarga", e => {
    const d = e.payload;
    if (d.fase === "bajando" && d.total) { $("#vozBarra i").style.width = (100 * d.hechos / d.total).toFixed(1) + "%"; $("#vozEstado").textContent = `Descargando la voz… ${(d.hechos / 1048576).toFixed(0)} de ${(d.total / 1048576).toFixed(0)} MB${RexTiempo.falta("voz", d.hechos, d.total)}`; }
    if (d.fase === "descomprimiendo") $("#vozEstado").textContent = "Descomprimiendo…";
  });
  await estadoVoz();

  /* ---------- idioma: se pregunta la primera vez ---------- */
  if (window.RexIdioma) {
    if (RexIdioma.primeraVez()) {
      const l = TAURI && await invoke("idioma_instalador").catch(() => null); // ya lo eligió al instalar
      // Sin ningún perfil no se pregunta: el comienzo de 3 pasos trae el idioma en el primero.
      if (window.RexComienzo && !(await window.RexPerfiles?.ultimoPerfil?.().catch(() => null))) {
        const suyo = l || (navigator.language || "es").slice(0, 2).toLowerCase();
        if (RexIdioma.IDIOMAS.some(x => x[0] === suyo)) RexIdioma.poner(suyo);
      } else if (l) RexIdioma.poner(l, true); else await RexIdioma.elegir();
    }
    const pintarIdiomas = () => { const c = $("#idiomas"); if (!c) return; c.innerHTML = RexIdioma.IDIOMAS.map(([id, n, f]) => `<button class="boton ${id === RexIdioma.actual ? "" : "sec"}" data-l="${id}">${f} ${n}</button>`).join(""); c.querySelectorAll("[data-l]").forEach(b => (b.onclick = () => { RexIdioma.poner(b.dataset.l); pintarIdiomas(); if (b.dataset.l !== "es") aviso("🌐 Traduciendo REX… la primera vez tarda un poco"); })); };
    pintarIdiomas();
  }

  /* ---------- pantalla de carga (solo al abrir REX, no al recargar) ---------- */
  const primeraCarga = sessionStorage.getItem("rex-saludo") !== "1";
  const oculto = !!TAURI && await invoke("arranque_oculto").catch(() => false); // se abrió con el PC, junto al reloj
  const directo = oculto || !!window.RexBienvenida?.config?.directo; // Ajustes › «Al abrir REX»: sin carga, saludo ni sonido
  let carga = null;
  if (window.RexCarga && primeraCarga && !directo) {
    const ult = window.RexPerfiles?.ultimoPerfil ? await RexPerfiles.ultimoPerfil().catch(() => null) : null;
    window.RexLogoSonido?.reproducir();
    // La animación completa solo la primera vez del día o tras actualizar; el resto, corta.
    const marcaCarga = new Date().toISOString().slice(0, 10) + "|" + VERSION;
    let minimoCarga = 400;
    try { if (localStorage.getItem("rex-carga-vista") !== marcaCarga) { minimoCarga = 1500; localStorage.setItem("rex-carga-vista", marcaCarga); } } catch (_) {}
    carga = await RexCarga.mostrar({
      version: VERSION, fondos: fondo, fondo: ult?.fondo, minimo: minimoCarga,
      tareas: [
        { texto: "Leyendo tu biblioteca", peso: 3, fn: async () => { if (TAURI) await window.REX_cargaBib; } }, // app.js ya la está leyendo: no leerla dos veces
        { texto: "Revisando tu equipo", peso: 2, fn: async () => { if (TAURI) await invoke("herramientas_estado"); } },
        { texto: "Preparando la voz y los sonidos", peso: 1, fn: async () => { await estadoVoz(); } },
        { texto: "Despertando a la mascota", peso: 1, fn: async () => {} },
        // Calienta el fondo animado y las letras mientras la pantalla de carga lo tapa:
        // así la bienvenida no da el tirón de la primera vez.
        { texto: "Preparando la pantalla", peso: 2, fn: async () => {
          try { await document.fonts?.ready; } catch (e) {}
          await new Promise(ok => { let n = 0; const t0 = performance.now(); const paso = () => (++n >= 45 || performance.now() - t0 > 700 ? ok() : requestAnimationFrame(paso)); requestAnimationFrame(paso); }); // gráfica débil: no esperar más de 0,7 s
        } },
      ],
    });
  }

  const finCarga = Math.round(performance.now());

  /* ---------- perfiles (al final: muestra la intro encima de todo) ---------- */
  if (window.RexPerfiles) {
    app = await RexPerfiles.iniciar({
      sinIntro: oculto || sessionStorage.getItem("rex-saludo") === "1",
      version: VERSION, novedades: NOVEDADES, fondos: fondo, motorVoz, fondoInicial: idFondo() === "propio" ? "agujero" : idFondo(),
      alCambiar: p => {
        const f = p.prefs.fondo;
        if (f && PREF.escena !== "propio") { PREF.escena = f === PREF.tema ? "estilo" : f; }
        if (p.prefs.calidad) PREF.fondoCal = p.prefs.calidad;
        if (p.prefs.fps) PREF.fondoFps = p.prefs.fps;
        guardarPref(); aplicarPref();
        // Con REX ya abierto: cada perfil trae sus propios ajustes, y si es nuevo, lo que contestó en las preguntas.
        const enAj = !!panelAjustes; if (app) salirAjustes();
        if (app) iniciarAjustes().then(() => { if (enAj) entrarAjustes(); }).then(() => { const v = window.RexAjustes?.v || {}; for (const k of ["masc.activa", "masc.personaje"]) if (k in v) alCambiarAjuste(k, v[k]); window.RexPremios?.entrar(); return window.RexPreguntas?.aplicarPendiente(); });
        window.RexCompanero?.perfil(); window.RexParaTi?.pintar();
        $("#fondoCalidad").value = PREF.fondoCal; $("#fondoFps").value = String(PREF.fondoFps);
        const saludo = $("#pag-inicio h1 span"); if (saludo) saludo.textContent = (p.sesiones > 1 ? "Hola de nuevo, " : ({ f: "Bienvenida, ", n: "Te damos la bienvenida, " }[p.saludo] || "Bienvenido, ")) + p.nombre;
      },
    });
    window.REX_APP = app;
    { const avisar = app.avisar, registrar = app.registrar;
      app.avisar = (t, op) => { if (!window.RexVivos?.guardarAviso(() => avisar(t, { ...op, voz: false }))) avisar(t, op); };
      app.registrar = (...a) => { if (aj("dt.estadisticas", true)) return registrar(...a).then(() => window.RexCompanero?.revisarNivel()); }; }
    // Si Ajustes se abrió antes de saber el perfil, estaba guardando en «general»: se vuelve a abrir con el perfil y lo que se cambió.
    await esperarPanel(); const abiertoAntes = !!panelAjustes; salirAjustes();
    await iniciarAjustes();
    if (Object.keys(sinPerfil).length) (await RexAjustes.cambiar(sinPerfil, app?.perfil?.id, { fondo, fijos: { "fondo.id": idAjuste() } })).forEach(k => alCambiarAjuste(k, sinPerfil[k]));
    if (abiertoAntes && enAjustes()) await entrarAjustes();
    // La mascota se podía cambiar sin tocar los ajustes del perfil: se igualan para no perder la que se usa.
    if (window.RexAjustes?.v && !window.RexPreguntas?.pendiente) await RexAjustes.cambiar({ "masc.personaje": PREF.mascotaTipo || "gato", "masc.activa": !!PREF.mascota }, app?.perfil?.id, { fondo });
    await window.RexPreguntas?.aplicarPendiente();
    window.RexPremios?.conectar({ perfil: () => app.perfil, guardar: app.guardar, revisarLogros: app.revisarLogros, mochi: () => (PREF.mascota ? mochi : null), personaje: () => PREF.mascotaTipo || "gato", ponerPersonaje: k => alCambiarAjuste("masc.personaje", k),
      ajustar: x => window.RexAjustar(x), avisar: (t, d) => { if (!window.RexVivos?.guardarAviso(() => aviso(`🎁 ${t}${d ? ": " + d : ""}`))) aviso(`🎁 ${t}${d ? ": " + d : ""}`); } });
    window.RexCompanero?.perfil();
    if (window.RexVivos) {
      RexVivos.iniciar({ fondo, base: () => window.RexAjustes?.v?.["fondo.id"] || (PREF.escena === "propio" ? "propio" : idFondo()), jugando: () => jugando.size > 0, juegos: () => JUEGOS });
      const irV = window.ir; window.ir = (pag, ...r) => { RexVivos.enPantalla(pag); return irV(pag, ...r); };
      $$(".nav-item").forEach(b => (b.onclick = () => ir(b.dataset.pag))); $$("[data-ir]").forEach(b => (b.onclick = () => ir(b.dataset.ir)));
      const detV = window.abrirDetalle; window.abrirDetalle = id => { detV(id); RexVivos.enJuego(JUEGOS.find(j => j.id === id)); };
    }
    window.RexParaTi?.iniciar();
    window.RexAvance?.iniciar();
    window.RexFluido?.iniciar({ fondo, jugando: () => jugando.size > 0 }); // después de Para ti: mide las portadas ya vestidas
    window.RexMando?.iniciar({ jugando: () => jugando.size > 0 });
    montarInicio();
    if (TAURI) setTimeout(() => window.RexActualizar?.vigilar(), 2500);
    { const volver = sessionStorage.getItem("rex-pagina"); if (volver && volver !== "inicio" && document.getElementById("pag-" + volver)) ir(volver); else alArrancar(); }
    novedadesInicio(); window.pintarPildora?.();
    if (primeraCarga) try { // «Cuánto tarda en abrir» (Ajustes › Avanzado): hasta terminar la carga, sin contar perfiles ni PIN
      const l = JSON.parse(localStorage.getItem("rex.arranque") || "[]"), len = carga?.tiempos?.slice().sort((a, b) => b.ms - a.ms)[0];
      l.push({ v: VERSION, ms: finCarga, lento: len ? [len.tarea, len.ms] : null });
      localStorage.setItem("rex.arranque", JSON.stringify(l.slice(-10)));
    } catch (e) {}
    sessionStorage.setItem("rex-saludo", "1"); // un solo saludo por cada vez que se abre REX
    window.RexComienzo?.llevar(); // usuario nuevo: a donde pidió ir (gana sobre «Al abrir REX, ir a»)
  }
  $("#btnCentro").onclick = () => app?.abrirCentro();
  $("#btnCambiarPerfil").onclick = () => app?.cambiarPerfil();
  $("#btnIntro").onclick = () => app?.verIntro();
})().catch(e => console.error("[REX] integración:", e));

/* ---------- Rueda del ratón: red de seguridad ----------
   Si la rueda cae sobre algo que no se puede desplazar (una tarjeta, un fondo, una ventana
   con el contenido recortado), se desplaza la zona más cercana que sí pueda. */
(() => {
  const puede = (el, dy) => el.scrollHeight > el.clientHeight + 1 && (dy > 0 ? el.scrollTop + el.clientHeight < el.scrollHeight - 1 : el.scrollTop > 0);
  const desplazable = el => /(auto|scroll|overlay)/.test(getComputedStyle(el).overflowY);
  function zonaDe(raiz, dy) {
    // El elemento desplazable más grande dentro de una ventana flotante.
    let mejor = null;
    for (const el of raiz.querySelectorAll("*")) if (el.clientHeight > 80 && desplazable(el) && puede(el, dy) && (!mejor || el.clientHeight > mejor.clientHeight)) mejor = el;
    return mejor;
  }
  document.addEventListener("wheel", e => {
    if (e.ctrlKey || e.defaultPrevented || !(e.target instanceof Element)) return;
    if (e.target.closest("select, textarea, input, canvas.rexm-no")) return;
    const dy = e.deltaMode === 1 ? e.deltaY * 40 : e.deltaMode === 2 ? e.deltaY * innerHeight : e.deltaY;
    if (!dy) return;
    let flotante = null;
    for (let el = e.target; el && el !== document.body; el = el.parentElement) {
      if (desplazable(el) && puede(el, dy)) return; // el navegador lo hace solo
      if (!flotante && getComputedStyle(el).position === "fixed") flotante = el;
    }
    const zona = (flotante && zonaDe(flotante, dy)) || document.querySelector(".contenido");
    if (zona && puede(zona, dy)) { zona.scrollBy({ top: dy, behavior: "auto" }); e.preventDefault(); }
  }, { passive: false, capture: true });
})();
// REX · enganche de las ideas «¿Qué me falta?» (8.3) y «Lo que REX cambió» (5.1) · Firmado: CAZU
// Pegar AL FINAL de ui/integracion.js (o cargar como archivo aparte después de integracion.js).
// Usa las variables de app.js: invoke, aviso, COMANDOS, JUEGOS, chCarpeta, chArchivo, chPaquete.
(() => {
  const inv = (c, a) => (window.rexInvoke ? window.rexInvoke(c, a) : invoke(c, a));
  const escuchar = (window.__TAURI__ && window.__TAURI__.event) ? window.__TAURI__.event.listen : null;
  if (window.RexQueFalta) RexQueFalta.conectar({
    invoke: inv, aviso, comandos: COMANDOS,
    actual: () => ({ carpeta: chCarpeta, archivo: chArchivo, paquete: chPaquete }),
  });
  if (window.RexHistorial) RexHistorial.conectar({
    invoke: inv, listen: escuchar, aviso, comandos: COMANDOS,
    juegos: () => JUEGOS,
    // Después de deshacer, refresca lo que esté abierto (partidas de Cheats y la biblioteca).
    alDeshacer: () => { try { if (chCarpeta) cargarPartidas(chArchivo); } catch (_) {} },
  });
})();
