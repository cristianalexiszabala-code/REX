// REX · Copyright (C) 2026 CAZU · Licencia GPL-3.0-or-later (ver LICENSE).
// Ajustes que antes estaban escondidos porque no hacían nada (revisión v11 #6):
//  - av.inicioWindows: abrir REX al encender el PC.   - av.bandeja: al cerrar, queda junto al reloj.
//  - at.paleta / at.ajustes / at.perfil: atajos de teclado que se pueden cambiar.
//  - mon.overlay + mon.posicion: mini panel (CPU, GPU, RAM) encima del juego mientras juegas.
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
  const jugandoAlgo = () => { try { return typeof jugando !== "undefined" && jugando.size > 0; } catch (x) { return false; } }; // eslint-disable-line no-undef
  async function abrirMini() {
    if (mini || !T?.webviewWindow) return;
    const W = 260, H = 46, m = 12, pos = v["mon.posicion"] || "si", sw = screen.availWidth, sh = screen.availHeight;
    const x = pos.endsWith("d") ? sw - W - m : m, y = pos.startsWith("i") ? sh - H - m : m;
    try {
      mini = new T.webviewWindow.WebviewWindow("monitor-mini", { url: "mini-monitor.html", title: "REX monitor", width: W, height: H, x, y, alwaysOnTop: true, decorations: false, transparent: true, skipTaskbar: true, focus: false, resizable: false, shadow: false });
      mini.once("tauri://error", () => { mini = null; });
    } catch (x) { mini = null; }
  }
  async function cerrarMini() {
    if (!mini) return;
    const w = mini; mini = null;
    try { await w.destroy(); } catch (x) {}
    if (!document.querySelector("#pag-monitor.visible") && T) inv("monitor_visible", { si: false }).catch(() => {});
  }
  setInterval(() => { (v["mon.overlay"] && jugandoAlgo()) ? abrirMini() : cerrarMini(); }, 2000);

  function cambio(k, val) {
    v[k] = val;
    if (k === "av.bandeja") bandeja(val);
    else if (k === "av.inicioWindows") inicio(!!val);
    else if (k === "mon.posicion" && mini) cerrarMini(); // se vuelve a abrir en la esquina nueva
  }
  async function iniciar(valores) {
    v = valores || {};
    if (v["av.bandeja"]) bandeja(true);
    // El interruptor muestra lo que de verdad hay en el sistema (pudo cambiarse fuera de REX).
    if (T) try { const real = await inv("inicio_sistema", { activar: null }); if (real !== !!v["av.inicioWindows"]) root.RexAjustes?.v && (root.RexAjustes.v["av.inicioWindows"] = real); } catch (x) {}
  }
  root.RexEscritorio = { iniciar, cambio, es, combo };
})(window);
