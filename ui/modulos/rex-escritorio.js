// REX · Copyright (C) 2026 CAZU · Licencia GPL-3.0-or-later (ver LICENSE).
// Ajustes que antes estaban escondidos porque no hacían nada (revisión v11 #6):
//  - av.inicioWindows: abrir REX al encender el PC.   - av.bandeja: al cerrar, queda junto al reloj.
//  - at.paleta / at.ajustes / at.perfil: atajos de teclado que se pueden cambiar.
//  - mon.overlay, mon.posicion, mon.tamano, mon.opacidad, mon.ver*: mini panel (FPS, CPU, GPU…) encima del juego.
// integracion.js llama a RexEscritorio.iniciar(valores) al cargar y a .cambio(k, v) en cada cambio.
(function (root) {
  "use strict";
  const T = root.__TAURI__, inv = (c, a) => (root.rexInvoke || T.core.invoke)(c, a);
  let v = {}, quitarCierre = null, mini = null;
  const aviso = (m, c) => (root.aviso ? root.aviso(m, c) : console.warn(m));

  /* ---------- atajos ---------- */
  const combo = e => [e.ctrlKey && "Ctrl", e.altKey && "Alt", e.shiftKey && "Shift", e.key.length === 1 ? e.key.toUpperCase() : e.key].filter(Boolean).join("+");
  const DEF = { "at.paleta": "Ctrl+K", "at.ajustes": "Ctrl+,", "at.perfil": "Ctrl+Shift+P" };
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
    if (si && !quitarCierre) {
      const w = T.window.getCurrentWindow();
      quitarCierre = await w.onCloseRequested(async ev => {
        ev.preventDefault(); await w.hide();
        if (!sessionStorage.getItem("rex.bandejaAvisada")) {
          sessionStorage.setItem("rex.bandejaAvisada", "1");
          try { const n = T.notification; if (n && await n.isPermissionGranted()) n.sendNotification({ title: "REX sigue aquí", body: "Está junto al reloj. Clic en el icono para abrirlo, o clic derecho → Salir." }); } catch (x) {}
        }
      });
    } else if (!si && quitarCierre) { quitarCierre(); quitarCierre = null; }
  }

  /* ---------- abrir al encender el PC ---------- */
  async function inicio(si) {
    if (!T) return;
    try { await inv("inicio_sistema", { activar: si }); } catch (x) { aviso(String(x), "var(--bad)"); }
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

  function cambio(k, val) {
    v[k] = val;
    if (k === "av.bandeja") bandeja(val);
    else if (k === "av.inicioWindows") inicio(!!val);
    else if (k.startsWith("mon.")) {
      if (!WIN && mini && k === "mon.posicion") cerrarMini(); // se vuelve a abrir en la esquina nueva
      if (WIN && ultimo !== "null") nativo(cfgMini()); // el panel nativo cambia al momento
      if (k === "mon.overlay" || k === "mon.verFps") prepararFps();
    }
  }
  async function iniciar(valores) {
    v = valores || {};
    if (v["av.bandeja"]) bandeja(true);
    prepararFps();
    // El interruptor muestra lo que de verdad hay en el sistema (pudo cambiarse fuera de REX).
    if (T) try { const real = await inv("inicio_sistema", { activar: null }); if (real !== !!v["av.inicioWindows"]) root.RexAjustes?.v && (root.RexAjustes.v["av.inicioWindows"] = real); } catch (x) {}
  }
  root.RexEscritorio = { iniciar, cambio, es, combo, fpsPermiso };
})(window);
