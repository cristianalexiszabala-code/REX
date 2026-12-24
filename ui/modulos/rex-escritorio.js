// REX · Copyright (C) 2026 CAZU · Licencia GPL-3.0-or-later (ver LICENSE).
// Ajustes que antes estaban escondidos porque no hacían nada (revisión v11 #6):
//  - av.inicioWindows: abrir REX al encender el PC.   - av.bandeja: al cerrar, queda junto al reloj.
//  - at.paleta / at.ajustes / at.perfil: atajos de teclado que se pueden cambiar.
//  - mon.overlay, mon.posicion, mon.tamano, mon.opacidad, mon.ver*: mini panel (FPS, CPU, GPU…) encima del juego.
// integracion.js llama a RexEscritorio.iniciar(valores) al cargar y a .cambio(k, v) en cada cambio.
(function (root) {
  "use strict";
  const T = root.__TAURI__, inv = (c, a) => (root.rexInvoke || T.core.invoke)(c, a);
  let v = {}, mini = null, oculto = false; // oculto: REX se abrió con el PC, junto al reloj
  const aviso = (m, c) => (root.aviso ? root.aviso(m, c) : console.warn(m));

  /* ---------- atajos ---------- */
  const combo = e => [e.ctrlKey && "Ctrl", e.altKey && "Alt", e.shiftKey && "Shift", e.key.length === 1 ? e.key.toUpperCase() : e.key].filter(Boolean).join("+");
  const DEF = { "at.paleta": "Ctrl+K", "at.ajustes": "Ctrl+,", "at.perfil": "Ctrl+Shift+P", "at.fondo": "F9", "at.modMenu": "Insert" };
  // ¿Esta tecla es el atajo «k»? (lo usan app.js e integracion.js en vez de la tecla fija)
  const es = (e, k) => combo(e) === (v[k] || DEF[k]);
  addEventListener("keydown", e => {
    if (e.defaultPrevented || e.repeat) return;
    if (es(e, "at.perfil") && root.RexPerfiles) { e.preventDefault(); document.getElementById("btnCambiarPerfil")?.click(); }
  });

  /* ---------- bandeja (junto al reloj) ---------- */
  async function bandeja(si) {
    if (!T) return;
    try { await inv("bandeja", { activar: !!si }); } catch (x) { aviso("No pude poner REX junto al reloj: " + x, "var(--bad)"); return; }
    if (si) menu(true);
  }
  async function esconder() {
    await T.window.getCurrentWindow().hide();
    if (sessionStorage.getItem("rex.bandejaAvisada")) return;
    sessionStorage.setItem("rex.bandejaAvisada", "1");
    try { const n = T.notification; if (n && await n.isPermissionGranted()) n.sendNotification({ title: "REX sigue aquí", body: "Está junto al reloj. Clic en el icono para abrirlo, o clic derecho → Salir." }); } catch (x) {}
  }

  /* ---------- cerrar REX ---------- */
  // Lo que se corta o se pierde al cerrar ahora mismo.
  async function enMarcha() {
    const l = [];
    /* eslint-disable no-undef */
    try { if (trCorriendo) l.push(`Se está traduciendo un juego (${document.getElementById("pct").textContent}). Lo ya traducido queda guardado y podrás seguir después.`); } catch (x) {}
    try { if (pendientes().length || fiPendientes().length) l.push("Cambiaste una partida y no la has guardado: esos cambios se pierden."); } catch (x) {}
    /* eslint-enable no-undef */
    if (root.RexParche?.ocupado()) l.push("REX está creando o poniendo un parche de traducción.");
    if (jugandoAlgo()) l.push("Tienes un juego abierto: REX dejará de contar el tiempo y los trucos en vivo se apagan.");
    if ((await inv("descargas_en_curso").catch(() => [])).length) l.push("Hay una descarga a medias.");
    return l;
  }
  const t = x => (root.RexIdioma?.t ? RexIdioma.t(x) : x); // eslint-disable-line no-undef
  let preguntando = false;
  async function salir(pedido) { // pedido: «Salir» junto al reloj. Ya es a propósito: solo pregunta si hay algo en marcha.
    if (preguntando) return;
    preguntando = true;
    try {
      const l = await enMarcha();
      if (l.length || (!pedido && v["av.preguntarCerrar"] !== false)) {
        if (pedido) { const w = T.window.getCurrentWindow(); await w.show(); await w.setFocus(); }
        const o = { titulo: t("¿Seguro que quieres cerrar REX?"), texto: l.length ? t("Ahora mismo:") + "\n" + l.map(x => "• " + t(x)).join("\n") : "", si: t("Cerrar REX"), no: t("Seguir en REX"), otro: t("Dejarlo junto al reloj"), foco: "no", peligro: true, casilla: l.length ? "" : t("No volver a preguntar si no hay nada en marcha") };
        const r = await root.RexDialogo.preguntar(o);
        if (!r) return;
        if (o.marcada) await root.RexAjustar?.({ "av.preguntarCerrar": false });
        if (r === "otro") { oculto = true; await inv("bandeja", { activar: true }); menu(true); return await esconder(); }
      }
      // Lo que cada módulo guarda al irse la página (monedas, última pantalla…).
      dispatchEvent(new Event("beforeunload")); dispatchEvent(new Event("pagehide"));
      await new Promise(ok => setTimeout(ok, 150));
      await inv("rex_salir");
    } catch (x) { aviso(String(x), "var(--bad)"); } finally { preguntando = false; }
  }
  // Cubre la X, Alt+F4 y «Cerrar ventana» en la barra de tareas.
  T?.window?.getCurrentWindow().onCloseRequested(async ev => {
    ev.preventDefault(); inv("cierre_visto").catch(() => {});
    if (v["av.bandeja"]) await esconder(); else await salir();
  });

  // Menú junto al reloj: últimos 3 juegos, modo de REX y conexión con el celular.
  let menuPuesto = "";
  async function menu(forzar) {
    if (!T || !root.RexAjustes?.texto || !(oculto || v["av.bandeja"])) return;
    const t = root.RexAjustes.texto, juegos = typeof JUEGOS !== "undefined" ? JUEGOS : []; // eslint-disable-line no-undef
    const cel = await inv("puente_estado").then(i => !!i.encendido, () => false), modo = root.RexAjustes.modoDe(root.RexAjustes.v || {});
    const m = {
      abrir: t("bdAbrir"), salir: t("bdSalir"), modo: t("bdModo"),
      juegos: juegos.filter(j => j.ultima_vez).sort((a, b) => b.ultima_vez - a.ultima_vez).slice(0, 3).map(j => ({ id: "jugar:" + j.id, texto: t("bdJugar").replace("{j}", () => j.nombre.slice(0, 40)) })),
      modos: root.RexAjustes.nombresModo().map(([id, texto]) => ({ id: "modo:" + id, texto, marcada: id === modo })),
      celular: { id: "celular", texto: t("bdCelular"), marcada: cel },
    }, s = JSON.stringify(m);
    if (s === menuPuesto && !forzar) return;
    try { await inv("bandeja_menu", { menu: m }); menuPuesto = s; } catch (x) { console.warn("menú junto al reloj:", x); }
  }
  async function alMenu(id) {
    if (id === "salir") { inv("cierre_visto").catch(() => {}); return salir(true); }
    const [q, ...r] = String(id).split(":"), val = r.join(":");
    try {
      if (q === "jugar") {
        // Extremo pregunta qué cerrar: hace falta ver la ventana.
        const j = JUEGOS.find(x => String(x.id) === val); // eslint-disable-line no-undef
        if (!j) return;
        if (j.acelerador === "extremo") { const w = T.window.getCurrentWindow(); await w.show(); await w.setFocus(); }
        await jugar(j.id); // eslint-disable-line no-undef
      } else if (q === "modo") root.RexModo?.(val);
      else if (q === "celular") { const i = await inv("puente_estado"); await inv(i.encendido ? "puente_apagar" : "puente_encender"); }
    } catch (x) { aviso(String(x), "var(--bad)"); }
    menu(true); // el sistema ya cambió la marca al hacer clic: dejarla como está de verdad
  }
  if (T?.event) {
    T.event.listen("bandeja", e => alMenu(e.payload));
    addEventListener("blur", () => menu()); addEventListener("rex:idioma", () => menu());
  }

  /* ---------- abrir al encender el PC ---------- */
  async function inicio(si) {
    if (!T) return;
    try { await inv("inicio_sistema", { activar: si, oculto: v["av.inicioOculto"] !== false }); } catch (x) { aviso(String(x), "var(--bad)"); }
  }

  /* ---------- mini monitor encima del juego ---------- */
  // Windows: ventanita nativa en Rust (monitor_mini, sin WebView, casi sin RAM).
  // Linux/Mac: la ventana web de antes (mini-monitor.html).
  const jugandoAlgo = () => { try { return typeof jugando !== "undefined" && jugando.size > 0; } catch (x) { return false; } }; // eslint-disable-line no-undef
  const WIN = /Windows/i.test(navigator.userAgent);
  const DATOS = [["fps", "mon.verFps"], ["gen", "mon.verGen"], ["bajo", "mon.verBajo"], ["ms", "mon.verMs"], ["cpu", "mon.verCpu"], ["gpu", "mon.verGpu"], ["ram", "mon.verRam"], ["vram", "mon.verVram"], ["bat", "mon.verBat"], ["temp", "mon.verTemp"]];
  const DEF_VER = { "mon.verFps": true, "mon.verGen": true, "mon.verCpu": true, "mon.verGpu": true, "mon.verRam": true, "mon.verTemp": true };
  const ver = k => (k in v ? !!v[k] : !!DEF_VER[k]);
  const cfgMini = () => ({ pos: v["mon.posicion"] || "si", escala: +v["mon.tamano"] || 1, opacidad: +v["mon.opacidad"] || 85, datos: DATOS.filter(([, k]) => ver(k)).map(([d]) => d) });
  let ultimo = "null";
  async function nativo(cfg) {
    const j = JSON.stringify(cfg);
    if (j === ultimo) return;
    ultimo = j;
    try { await inv("monitor_mini", { cfg }); } catch (x) { ultimo = "null"; }
  }
  async function abrirMini() {
    if (WIN) return nativo(cfgMini());
    if (mini || !T?.webviewWindow) return;
    const W = 260, H = 46, m = 12, pos = v["mon.posicion"] || "si", sw = screen.availWidth, sh = screen.availHeight;
    const x = pos.endsWith("d") ? sw - W - m : pos.endsWith("c") ? (sw - W) / 2 : m, y = pos.startsWith("i") ? sh - H - m : pos.startsWith("c") ? (sh - H) / 2 : m;
    try {
      mini = new T.webviewWindow.WebviewWindow("monitor-mini", { url: "mini-monitor.html", title: "REX monitor", width: W, height: H, x, y, alwaysOnTop: true, decorations: false, transparent: true, skipTaskbar: true, focus: false, resizable: false, shadow: false });
      mini.once("tauri://error", () => { mini = null; });
    } catch (x) { mini = null; }
  }
  async function cerrarMini() {
    if (WIN) return nativo(null);
    if (!mini) return;
    const w = mini; mini = null;
    try { await w.destroy(); } catch (x) {}
    if (!document.querySelector("#pag-monitor.visible") && T) inv("monitor_visible", { si: false }).catch(() => {});
  }
  if (T) setInterval(() => { (v["mon.overlay"] && jugandoAlgo()) ? abrirMini() : cerrarMini(); }, 2000);

  // PresentMon se baja la primera vez que el usuario pide ver FPS (con huella, ver monitor.rs).
  let bajando = false;
  async function prepararFps() {
    if (!WIN || bajando || !v["mon.overlay"] || !ver("mon.verFps")) return;
    try {
      const e = await inv("monitor_fps_estado");
      if (e.listo) return;
      bajando = true;
      await inv("monitor_fps_preparar");
      aviso("Listo: REX ya puede medir FPS.");
    } catch (x) { aviso("No pude bajar PresentMon para los FPS: " + x, "var(--bad)"); } finally { bajando = false; }
  }
  async function fpsPermiso(btn) {
    if (!WIN) return aviso("Solo hace falta en Windows.");
    if (btn) btn.disabled = true;
    try {
      await inv("monitor_fps_permiso");
      aviso("Listo. Cierra sesión en Windows y vuelve a entrar para que los FPS se vean.");
    } catch (x) { aviso(String(x), "var(--bad)"); } finally { if (btn) btn.disabled = false; }
  }

  // Menú de trucos de dentro del juego: REX pone al día los juegos que ya lo tienen.
  let tMenu = 0;
  function menuJuego(espera) {
    clearTimeout(tMenu);
    try { localStorage.setItem("rex.teclaMenu", v["at.modMenu"] || "Insert"); } catch (x) {} // la lee la ventana de trucos
    if (T) tMenu = setTimeout(async () => {
      try {
        const m = await inv("modmenu_ajustes", { tecla: v["at.modMenu"] || "Insert", opacidad: +v["ch.opacidad"] || 95, tamano: +v["ch.tamano"] || 100, posicion: v["ch.posicion"] || "centro", pausar: v["ch.pausa"] !== false, favoritos: v["ch.favoritos"] !== false });
        if (m && espera) aviso(m, "var(--bad)");
      } catch (x) { console.warn("modmenu", x); }
    }, espera);
  }

  // El celular puede copiar cómo se ve REX aquí («Igual que en el PC», en sus Ajustes).
  let tAspecto = 0;
  function aspecto() {
    clearTimeout(tAspecto);
    if (T) tAspecto = setTimeout(() => inv("movil_aspecto", { idioma: document.documentElement.lang || "es", acento: document.documentElement.style.getPropertyValue("--rx-acento").trim(), fondo: v["fondo.id"] || "", mascota: v["masc.personaje"] || "" }).catch(x => console.warn("aspecto", x)), 700);
  }

  function cambio(k, val) {
    v[k] = val;
    if (["idioma.app", "ui.acento", "fondo.id", "masc.personaje"].includes(k) || k[0] === "_") aspecto();
    if (k === "at.modMenu" || k.startsWith("ch.") || k[0] === "_") menuJuego(600);
    if (k === "av.bandeja") bandeja(val);
    else if (k === "av.inicioWindows") inicio(!!val);
    else if (k === "av.inicioOculto") { if (v["av.inicioWindows"]) inicio(true); }
    else if (k === "ui.modo") menu();
    else if (k.startsWith("mon.")) {
      if (!WIN && mini && k === "mon.posicion") cerrarMini(); // se vuelve a abrir en la esquina nueva
      if (WIN && ultimo !== "null") nativo(cfgMini()); // el panel nativo cambia al momento
      if (k === "mon.overlay" || k === "mon.verFps") prepararFps();
    }
  }
  async function iniciar(valores) {
    v = valores || {};
    menuJuego(0); aspecto();
    if (T) oculto = await inv("arranque_oculto").catch(() => false);
    if (v["av.bandeja"]) bandeja(true); else menu();
    prepararFps();
    // El interruptor muestra lo que de verdad hay en el sistema (pudo cambiarse fuera de REX).
    if (T) try { const real = await inv("inicio_sistema", { activar: null, oculto: null }); if (real !== !!v["av.inicioWindows"]) root.RexAjustes?.v && (root.RexAjustes.v["av.inicioWindows"] = real); } catch (x) {}
  }
  root.RexEscritorio = { tecla: k => v[k] || DEF[k], iniciar, cambio, es, combo, fpsPermiso };
})(window);
