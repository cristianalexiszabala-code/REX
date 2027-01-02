/*! REX Mando v1.0 · botones táctiles para jugar en el celular
 *  Va DENTRO de la página del juego (lo inyecta REX junto a shim.js). Manda teclas de verdad
 *  (keydown/keyup con key, code y keyCode), así sirve para RPG Maker MV/MZ, EasyRPG (2000/2003),
 *  TyranoBuilder y juegos HTML que se juegan con teclado.
 *  - Cruz de movimiento y cruz normal (las dos a la vez), botones A/B/X/Y, L/R, Correr, Menú… cada uno con su tecla.
 *  - Modo editar: arrastrar, cambiar tamaño, tecla, forma y texto; añadir y quitar botones.
 *  - Varias configuraciones (perfiles) y cambio rápido; cada juego recuerda la suya.
 *  - Teclado en pantalla (con ñ y tildes) para escribir nombres o usar teclas raras.
 *  - 11 estilos inspirados en los fondos de REX. No estorba: se aclara solo, se esconde si
 *    conectas un mando o teclado físico, y respeta los bordes del celular.
 *  Sin canvas ni bucles: solo DOM y CSS (casi no gasta RAM ni batería).
 *  API: RexMando.mostrar() .ocultar() .editar() .teclado() .perfil(nombre) .estilo(id) .exportar() .importar(json)
 *  Firmado: CAZU
 */
(function (root) {
"use strict";
if (root.RexMando) return;

/* ---------- teclas ---------- */
const TECLAS = {
  arriba: ["ArrowUp", "ArrowUp", 38], abajo: ["ArrowDown", "ArrowDown", 40], izquierda: ["ArrowLeft", "ArrowLeft", 37], derecha: ["ArrowRight", "ArrowRight", 39],
  ok: ["Enter", "Enter", 13], cancelar: ["Escape", "Escape", 27], z: ["z", "KeyZ", 90], x: ["x", "KeyX", 88], c: ["c", "KeyC", 67], a: ["a", "KeyA", 65], s: ["s", "KeyS", 83],
  d: ["d", "KeyD", 68], q: ["q", "KeyQ", 81], w: ["w", "KeyW", 87], shift: ["Shift", "ShiftLeft", 16], ctrl: ["Control", "ControlLeft", 17], espacio: [" ", "Space", 32],
  pagarriba: ["PageUp", "PageUp", 33], pagabajo: ["PageDown", "PageDown", 34], tab: ["Tab", "Tab", 9], f5: ["F5", "F5", 116], insert: ["Insert", "Insert", 45],
  "1": ["1", "Digit1", 49], "2": ["2", "Digit2", 50], "3": ["3", "Digit3", 51], "4": ["4", "Digit4", 52], "5": ["5", "Digit5", 53]
};
const NOMBRE_TECLA = { arriba: "↑", abajo: "↓", izquierda: "←", derecha: "→", ok: "Aceptar (Enter)", cancelar: "Cancelar / Menú (Esc)", z: "Z", x: "X", c: "C", a: "A", s: "S", d: "D", q: "Q (página ←)", w: "W (página →)",
  shift: "Correr (Shift)", ctrl: "Saltar texto (Ctrl)", espacio: "Espacio", pagarriba: "Re Pág", pagabajo: "Av Pág", tab: "Tab", f5: "F5", insert: "Insert", "1": "1", "2": "2", "3": "3", "4": "4", "5": "5" };
// Cruz que manda WASD: nombres aparte para que no se confundan con los botones A, S o W.
Object.assign(TECLAS, { wasd_arriba: TECLAS.w, wasd_abajo: TECLAS.s, wasd_izquierda: TECLAS.a, wasd_derecha: TECLAS.d });
const CONTRARIA = {};
[["arriba", "abajo"], ["izquierda", "derecha"], ["wasd_arriba", "wasd_abajo"], ["wasd_izquierda", "wasd_derecha"]].forEach(([a, b]) => { CONTRARIA[a] = b; CONTRARIA[b] = a; });
// A body (no a document): así la tecla llega también a quien escucha en body (RetroArch, XP/VX/VX Ace).
const objetivo = () => document.activeElement || document.body || document;
function tecla(id, tipo) {
  const t = TECLAS[id] || [id, id.length === 1 ? "Key" + id.toUpperCase() : id, id.length === 1 ? id.toUpperCase().charCodeAt(0) : 0];
  const ev = new KeyboardEvent(tipo, { key: t[0], code: t[1], keyCode: t[2], which: t[2], bubbles: true, cancelable: true, shiftKey: tipo === "keydown" && id === "shift" });
  try { if (ev.keyCode !== t[2]) { Object.defineProperty(ev, "keyCode", { get: () => t[2] }); Object.defineProperty(ev, "which", { get: () => t[2] }); } } catch (e) {}
  ev.__rex = true; objetivo().dispatchEvent(ev);
}
const presionadas = new Map();   // tecla -> cuántos dedos la tienen
// Con dos cruces puede haber un dedo en cada una: de dos flechas contrarias manda la última tocada.
const tapadas = new Set();   // flechas que siguen con el dedo encima, pero calladas por la contraria
function bajar(id) {
  const n = presionadas.get(id) || 0, o = CONTRARIA[id]; presionadas.set(id, n + 1);
  if (o && presionadas.has(o) && !tapadas.has(o)) { tapadas.add(o); tecla(o, "keyup"); }
  if (tapadas.delete(id) || !n) { desde.set(id, performance.now()); tecla(id, "keydown"); }
}
// Un toque muy rápido puede caer entre dos cuadros del juego y perderse: la tecla queda abajo al menos 70 ms.
const desde = new Map();
function subir(id) {
  const n = presionadas.get(id) || 0;
  if (n > 1) return presionadas.set(id, n - 1);
  presionadas.delete(id);
  if (tapadas.delete(id)) return;
  const soltar = () => { tecla(id, "keyup"); const o = CONTRARIA[id]; if (o && presionadas.has(o) && tapadas.delete(o)) tecla(o, "keydown"); };
  const falta = 70 - (performance.now() - (desde.get(id) || 0));
  falta > 0 ? setTimeout(() => !presionadas.has(id) && soltar(), falta) : soltar();
}
function soltarTodo() { [...presionadas.keys()].forEach(id => tecla(id, "keyup")); presionadas.clear(); tapadas.clear(); }
const vibrar = ms => { if (cfg.vibrar && navigator.vibrate) try { navigator.vibrate(ms); } catch (e) {} };

/* ---------- perfiles ---------- */
// x, y = centro en % de la pantalla (y desde arriba); t = tamaño en px de referencia; k = tecla
const B = (id, tipo, x, y, t, k, txt, forma) => ({ id, tipo, x, y, t, k, txt, forma: forma || "circulo" });
const V = (c, x, y) => Object.assign(c, { v: { x, y } });
const PERFILES_BASE = {
  // Dos cruces. `v` es su sitio con el celular en vertical.
  "RPG clásico": [V(B("pal", "palanca", 13, 76, 138), 20, 86), V(B("cruz", "cruceta", 13, 38, 104), 20, 71), B("a", "boton", 88, 74, 74, "ok", "A"), B("b", "boton", 77, 86, 64, "cancelar", "B"),
    B("correr", "boton", 76, 63, 52, "shift", "Correr", "pildora"), V(B("l", "boton", 13, 12, 44, "pagarriba", "L", "pildora"), 12, 58), B("r", "boton", 92, 40, 44, "pagabajo", "R", "pildora"),
    B("menu", "boton", 92, 9, 40, "cancelar", "☰", "cuadro")],
  "Una mano": [B("pal", "palanca", 74, 74, 150), B("a", "boton", 26, 78, 76, "ok", "A"), B("b", "boton", 12, 66, 60, "cancelar", "B"), B("menu", "boton", 8, 9, 40, "cancelar", "☰", "cuadro")],
  "Palanca": [B("pal", "palanca", 16, 74, 160), B("a", "boton", 88, 72, 74, "ok", "A"), B("b", "boton", 78, 85, 62, "cancelar", "B"), B("x", "boton", 78, 60, 52, "shift", "X"),
    B("menu", "boton", 92, 9, 40, "cancelar", "☰", "cuadro")],
  // En columna a la derecha: así no tapan la caja de texto y caben en la franja del celular acostado.
  "Novela visual": [B("ok", "boton", 89, 87, 66, "ok", "▶"), B("auto", "boton", 89, 72, 46, "a", "Auto", "pildora"), B("saltar", "boton", 89, 60, 46, "ctrl", "Saltar", "pildora"),
    B("menu", "boton", 92, 9, 40, "cancelar", "☰", "cuadro")],
  "Solo cruceta": [B("cruz", "cruceta", 15, 76, 150), B("a", "boton", 88, 78, 70, "ok", "A")]
};
// El «RPG clásico» de antes (una sola cruz): sirve para saber si la persona lo había cambiado.
const RPG_VIEJO = [B("cruz", "cruceta", 15, 76, 150), B("a", "boton", 88, 74, 74, "ok", "A"), B("b", "boton", 77, 86, 64, "cancelar", "B"),
  B("correr", "boton", 76, 63, 52, "shift", "Correr", "pildora"), B("l", "boton", 8, 46, 44, "pagarriba", "L", "pildora"), B("r", "boton", 92, 46, 44, "pagabajo", "R", "pildora"),
  B("menu", "boton", 92, 9, 40, "cancelar", "☰", "cuadro")];
const copiar = x => JSON.parse(JSON.stringify(x, (k, v) => k === "_el" ? undefined : v));
const CRUZ = { palanca: { id: "pal", t: 138, nombre: "Cruz de movimiento" }, cruceta: { id: "cruz", t: 104, nombre: "Cruz normal" } };
const lugar = (c, vert) => vert && c.v ? c.v : c;
// Primer sitio donde una cruz nueva no pisa nada, mirando aparte el celular acostado y en vertical.
const SITIOS = [[[13, 76], [13, 38], [30, 70], [13, 57], [50, 80], [68, 40], [50, 22]], [[20, 86], [20, 71], [50, 86], [20, 56], [50, 72], [50, 56], [20, 40]]];
function lugarLibre(tipo, lista, escala) {
  const largo = Math.max(innerWidth, innerHeight) || 850, corto = Math.min(innerWidth, innerHeight) || 390;
  const sp = Math.max(.7, Math.min(1.35, corto / 400)) * (escala || 1);
  const [a, v] = [false, true].map(vert => {
    const w = vert ? corto : largo, h = vert ? largo : corto, mio = CRUZ[tipo].t * sp;
    const pisa = ([x, y]) => lista.reduce((n, c) => {
      if (c.oculto) return n;
      const p = lugar(c, vert), alto = c.t * sp, ancho = alto * (c.forma === "pildora" ? 1.7 : 1);
      const dx = (mio + ancho) / 2 - Math.abs(x - p.x) * w / 100, dy = (mio + alto) / 2 - Math.abs(y - p.y) * h / 100;
      return n + (dx > 0 && dy > 0 ? dx * dy : 0);
    }, 0);
    const [x, y] = SITIOS[+vert].reduce((m, s) => pisa(s) < pisa(m) ? s : m);
    return { x, y };
  });
  return { x: a.x, y: a.y, v };
}
function nuevaCruz(tipo, lista, escala) {
  const d = CRUZ[tipo], id = lista.some(c => c.id === d.id) ? d.id + Date.now().toString(36) : d.id, p = lugarLibre(tipo, lista, escala);
  const c = Object.assign(B(id, tipo, p.x, p.y, d.t), { v: p.v }); lista.push(c); return c;
}
// Lo guardado pisa los perfiles de fábrica: sin esto, quien ya jugaba no vería la segunda cruz. Una sola vez.
const firma = l => JSON.stringify(l.map(c => Object.keys(c).filter(k => k !== "_el" && c[k] !== undefined).sort().map(k => [k, c[k]])));
function ponerAlDia(g) {
  if (!g || g.v >= 2) return;
  const l = g.perfiles?.["RPG clásico"];
  if (l) {
    if (firma(l) === firma(RPG_VIEJO)) g.perfiles["RPG clásico"] = copiar(PERFILES_BASE["RPG clásico"]);
    else Object.keys(CRUZ).forEach(t => l.some(c => c.tipo === t) || nuevaCruz(t, l, g.escala));
  }
  g.v = 2;
}
const ESTILOS = [["agujero", "Agujero"], ["quasar", "Quasar"], ["ojo", "Ojo"], ["neon", "Neón"], ["galaxia", "Galaxia"], ["aurora", "Aurora"], ["oceano", "Océano"],
  ["retro", "Retro"], ["suave", "Suave"], ["pop", "Pop"], ["cristal", "Cristal"], ["minimo", "Mínimo"]];
// Nombre que se ve (la clave guardada no cambia).
const NOMBRES = { "Palanca": "Palanca grande", "Solo cruceta": "Cruz y un botón" };
const nombre = n => NOMBRES[n] || n;
const MOTOR_PERFIL = m => /tyrano|renpy|novela|kirikiri/i.test(m || "") ? "Novela visual" : "RPG clásico";

const LS = "rex.mando";
const J = root.REX_JUEGO || {};
let cfg = { v: 2, perfiles: JSON.parse(JSON.stringify(PERFILES_BASE)), porJuego: {}, estilo: "", opacidad: .55, escala: 1, vibrar: true, aclarar: true, esconderFisico: true, zurdo: false, cerrados: {} };
try { const g = JSON.parse(localStorage.getItem(LS) || "null"); if (g) ponerAlDia(g), cfg = Object.assign(cfg, g, { perfiles: Object.assign({}, cfg.perfiles, g.perfiles || {}) }); } catch (e) {}
// Lo elegido en Ajustes de la app, una sola vez por cambio (después manda lo que se toque aquí).
try { const m = JSON.parse(new URLSearchParams(location.search).get("mando") || "null"); if (m && m.sello !== cfg.sello) { Object.assign(cfg, { escala: Math.max(.6, Math.min(1.6, +m.escala || 1)), vibrar: m.vibrar !== false, sello: m.sello }); localStorage.setItem(LS, JSON.stringify(cfg)); } } catch (e) {}
// El fondo elegido en la app sirve de estilo por defecto.
if (!cfg.estilo) { try { cfg.estilo = (JSON.parse(localStorage.getItem("rex.movil.diseno") || "{}").fondo) || J.fondo || "neon"; } catch (e) { cfg.estilo = "neon"; } }
// Copia limpia: con los elementos de la página dentro (_el) el mensaje falla y la app no se entera.
const guardar = () => { try { localStorage.setItem(LS, JSON.stringify(cfg)); } catch (e) {} try { parent !== root && parent.postMessage({ rex: true, id: J.id, op: "mando", cfg: copiar(cfg) }, "*"); } catch (e) {} };
const clave = J.id || location.pathname.split("/")[1] || "juego";
let nombrePerfil = cfg.porJuego[clave] || MOTOR_PERFIL(J.motor);
if (!cfg.perfiles[nombrePerfil]) nombrePerfil = Object.keys(cfg.perfiles)[0];
const perfil = () => cfg.perfiles[nombrePerfil];

/* ---------- estilos ---------- */
const CSS = `
.rxmd{position:fixed;top:0;right:0;bottom:0;left:0;z-index:2147480000;pointer-events:none;font-family:system-ui,"Segoe UI",Roboto,sans-serif;-webkit-user-select:none;user-select:none;touch-action:none;
  --c1:#a77bff;--c2:#3de1ff;--fondo:rgba(14,10,24,.42);--borde:rgba(255,255,255,.35);--texto:#fff;--brillo:0 0 14px var(--c1);--op:.55;
  padding:env(safe-area-inset-top) env(safe-area-inset-right) env(safe-area-inset-bottom) env(safe-area-inset-left)}
.rxmd.oculto .rxmd-c{opacity:0!important;pointer-events:none!important;transform:translate(-50%,-50%) scale(.8)}
.rxmd.cerrado .rxmd-c,.rxmd.cerrado .rxmd-zona{display:none}
.rxmd-c{position:absolute;pointer-events:auto;transform:translate(-50%,-50%);opacity:var(--op);transition:opacity .35s,transform .2s;touch-action:none;color:var(--texto)}
.rxmd.quieto .rxmd-c{opacity:calc(var(--op) * .55)}
.rxmd-c.on,.rxmd-c:active{opacity:calc(var(--op) + .3)!important}
/* botón */
.rxmd-b{display:grid;place-items:center;border-radius:50%;background:var(--fondo);border:2px solid var(--borde);font-weight:800;letter-spacing:.02em;
  box-shadow:inset 0 2px 0 rgba(255,255,255,.12),0 4px 14px rgba(0,0,0,.35);transition:transform .08s,box-shadow .12s,background .12s,opacity .35s}
.rxmd-b.pildora{border-radius:999px}.rxmd-b.cuadro{border-radius:28%}
.rxmd-b.on{transform:translate(-50%,-50%) scale(.9);background:color-mix(in srgb,var(--c1) 55%,transparent);box-shadow:var(--brillo),inset 0 0 12px rgba(255,255,255,.25)}
.rxmd-b.fija{outline:2px solid var(--c1);outline-offset:3px}
/* cruceta */
.rxmd-cruz{position:absolute}
.rxmd-cruz i{position:absolute;background:var(--fondo);border:2px solid var(--borde);box-shadow:inset 0 2px 0 rgba(255,255,255,.1),0 4px 14px rgba(0,0,0,.3);transition:background .1s,box-shadow .1s}
.rxmd-cruz i.v{left:33.3%;width:33.4%;top:0;height:100%;border-radius:22% / 10%}.rxmd-cruz i.h{top:33.3%;height:33.4%;left:0;width:100%;border-radius:10% / 22%}
.rxmd-cruz b{position:absolute;width:33.4%;height:33.4%;display:grid;place-items:center;font-size:calc(var(--s) * .13);opacity:.75;transition:background .1s,box-shadow .1s,opacity .1s;border-radius:18%}
.rxmd-cruz b.on{background:color-mix(in srgb,var(--c1) 60%,transparent);box-shadow:var(--brillo);opacity:1}
.rxmd-cruz .u{left:33.3%;top:0}.rxmd-cruz .d{left:33.3%;bottom:0}.rxmd-cruz .l{left:0;top:33.3%}.rxmd-cruz .r{right:0;top:33.3%}
/* palanca */
.rxmd-pal{border-radius:50%;background:radial-gradient(circle,rgba(255,255,255,.04),var(--fondo) 70%);border:2px solid var(--borde)}
.rxmd-pal u{position:absolute;left:50%;top:50%;width:44%;height:44%;margin:-22% 0 0 -22%;border-radius:50%;background:color-mix(in srgb,var(--c1) 35%,var(--fondo));border:2px solid var(--borde);box-shadow:0 4px 14px rgba(0,0,0,.4);transition:transform .12s}
.rxmd-pal.on u{transition:none;box-shadow:var(--brillo)}
/* pastilla para cambiar de configuración */
.rxmd-pill{position:absolute;left:calc(8px + env(safe-area-inset-left));top:calc(8px + env(safe-area-inset-top));pointer-events:auto;display:flex;gap:4px;align-items:center;padding:4px;border-radius:999px;background:rgba(10,7,18,.45);border:1px solid rgba(255,255,255,.18);opacity:.5;transition:opacity .3s}
.rxmd-pill:active,.rxmd-pill.abierta{opacity:1}
.rxmd-pill button{width:34px;height:34px;border-radius:50%;border:0;background:none;color:#fff;font-size:16px;display:grid;place-items:center}
.rxmd-pill button:active{background:rgba(255,255,255,.15)}
.rxmd-aviso{position:absolute;left:50%;top:calc(14px + env(safe-area-inset-top));transform:translate(-50%,-10px);opacity:0;transition:.25s;background:rgba(10,7,18,.85);color:#fff;font-size:13px;padding:7px 14px;border-radius:999px;border:1px solid rgba(255,255,255,.15);pointer-events:none;white-space:nowrap}
.rxmd-aviso.ver{opacity:1;transform:translate(-50%,0)}
/* menú y paneles: el mismo estilo de todos los menús de REX dentro del juego */
.rxmd-panel{position:absolute;pointer-events:auto;background:#17181a;color:#ececea;border:1px solid #2c2e31;border-radius:6px;padding:12px;font-size:15px;line-height:1.35;display:grid;gap:10px;max-height:calc(100% - 24px);overflow:auto}
.rxmd-panel h4{margin:0;font-size:13px;font-weight:400;color:#9a9ca0}
.rxmd-panel .fila{display:flex;gap:6px;flex-wrap:wrap;align-items:center}
.rxmd-panel button,.rxmd-panel select,.rxmd-panel input[type=text]{font:inherit;color:#ececea;background:none;border:1px solid #46494e;border-radius:6px;padding:8px 11px;min-height:44px}
.rxmd-panel input[type=text]{background:#0f1011}.rxmd-panel select{background:#0f1011}.rxmd-panel select option{color:#ececea}
.rxmd-panel button:active{background:#26282b}
.rxmd-panel button.si,.rxmd-panel button[aria-pressed=true]{background:#ececea;border-color:#ececea;color:#17181a;font-weight:600}
.rxmd-panel :focus-visible{outline:2px solid #ececea;outline-offset:1px}
.rxmd-panel label{display:flex;gap:12px;align-items:center;justify-content:space-between;min-height:44px}
.rxmd-panel input[type=range]{flex:1;accent-color:#ececea;min-width:100px}
/* Sí/No: interruptor */
.rxmd-panel input[type=checkbox]{-webkit-appearance:none;appearance:none;flex:none;position:relative;width:38px;height:22px;margin:0;border-radius:11px;background:#45484d}
.rxmd-panel input[type=checkbox]::after{content:"";position:absolute;left:2px;top:2px;width:18px;height:18px;border-radius:50%;background:#d9d9d7}
.rxmd-panel input[type=checkbox]:checked{background:#f0b429}.rxmd-panel input[type=checkbox]:checked::after{left:18px;background:#17181a}
/* menú: pegado a la izquierda y a toda la altura; cabecera fija y se desplaza lo de abajo */
.rxmd-velo{position:absolute;top:0;right:0;bottom:0;left:0;pointer-events:auto}
.rxmd .rxmd-panel.rxmd-menu{left:0;top:0;bottom:0;width:min(352px,100%);max-height:none;box-sizing:border-box;border-width:0 1px 0 0;border-radius:0;display:flex;flex-direction:column;gap:0;padding:env(safe-area-inset-top) 0 env(safe-area-inset-bottom) env(safe-area-inset-left);overflow:hidden}
.rxmd-cab{display:flex;flex:none;gap:8px;align-items:center;min-height:52px;padding:0 10px;border-bottom:1px solid #2c2e31}
.rxmd-cab b{flex:1;min-width:0;font-size:17px;font-weight:600;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}
.rxmd-panel .rxmd-cab button{white-space:nowrap;border-color:transparent}
.rxmd-panel .rxmd-cab button[data-m=volver]{font-size:24px;line-height:1;color:#9a9ca0;min-width:44px;padding:0}
.rxmd-panel button.sale{color:#ef7a6d}
.rxmd-cuerpo{overflow:auto;overscroll-behavior:contain;min-height:0;flex:1;padding:0 0 12px}
.rxmd-cuerpo>h4{padding:16px 18px 4px}
.rxmd-cuerpo>label{padding:2px 18px}
.rxmd-tarj{position:relative;display:flex;align-items:center;min-width:0}
.rxmd-panel .rxmd-tarj>button[data-perfil]{flex:1;min-width:0;display:flex;gap:12px;align-items:center;text-align:left;border:0;border-radius:0;padding:7px 18px;min-height:56px}
.rxmd-panel .rxmd-tarj>button[data-borrarp]{flex:none;border:0;color:#ef7a6d;padding:0 14px}
.rxmd-tarj .conf{display:flex;flex:1;gap:8px;align-items:center;justify-content:space-between;padding:6px 18px;min-height:56px;color:#ef7a6d}
.rxmd-tarj .conf .fila button{color:#ececea}
.rxmd-mini{display:block;flex:none;position:relative;width:72px;height:41px;border-radius:4px;background:#0f1011;overflow:hidden}
.rxmd-mini i{position:absolute;transform:translate(-50%,-50%);border-radius:50%;background:rgba(255,255,255,.75);font-style:normal;display:flex;align-items:center;justify-content:center}
.rxmd-mini i.pildora{border-radius:99px}.rxmd-mini i.cuadro{border-radius:25%}
.rxmd-mini i.palanca{background:none;border:2px solid #ececea;box-sizing:border-box}
.rxmd-mini i.cruceta{background:none;color:#ececea;font-size:13px;line-height:1}
.rxmd-panel .rxmd-cuerpo .rxmd-grandes button{display:flex;justify-content:space-between;align-items:center;width:100%;border:0;border-radius:0;padding:0 18px;min-height:48px;text-align:left}
.rxmd-grandes button[data-m=editar]::after,.rxmd-grandes button[data-m=tec]::after{content:"›";color:#9a9ca0}
.rxmd-grandes{border-top:1px solid #2c2e31;margin-top:6px;padding-top:6px}
.rxmd-panel summary{display:flex;align-items:center;justify-content:space-between;min-height:48px;padding:0 18px;cursor:pointer;list-style:none}
.rxmd-panel summary::-webkit-details-marker{display:none}
.rxmd-panel summary::after{content:"›";color:#9a9ca0}.rxmd-panel details[open]>summary::after{transform:rotate(90deg)}
.rxmd-panel details>.fila,.rxmd-panel details>.rxmd-estilos{padding:4px 18px 10px}
.rxmd-panel details>label{padding:2px 18px}
.rxmd-panel details>.fila>label{width:100%}
.rxmd-extra{display:none}.con-mas .rxmd-extra{display:contents}
.rxmd-estilos{display:grid;grid-template-columns:repeat(4,1fr);gap:6px}
.rxmd-estilos button{padding:6px 2px!important;font-size:12px!important;display:grid;gap:4px;justify-items:center}
.rxmd-estilos button i{width:26px;height:26px;border-radius:50%;background:var(--m);border:2px solid var(--mb)}
/* editar */
.rxmd.editando{background:repeating-linear-gradient(0deg,transparent 0 calc(5% - 1px),rgba(255,255,255,.05) calc(5% - 1px) 5%),repeating-linear-gradient(90deg,transparent 0 calc(5% - 1px),rgba(255,255,255,.05) calc(5% - 1px) 5%),rgba(0,0,0,.35);pointer-events:auto}
.rxmd.editando .rxmd-c{opacity:.95!important;outline:1px dashed rgba(255,255,255,.4);outline-offset:4px}
.rxmd.editando .rxmd-c.sel{outline:2px solid #f0b429;outline-offset:5px}
.rxmd-barra{left:50%;top:calc(8px + env(safe-area-inset-top));transform:translateX(-50%);display:flex;gap:6px;flex-wrap:wrap;justify-content:center;width:max-content;max-width:calc(100% - 16px);padding:8px}
.rxmd-prop{left:50%;bottom:calc(10px + env(safe-area-inset-bottom));transform:translateX(-50%);width:min(420px,calc(100% - 16px))}
/* lo que queda debajo de los paneles también se puede tocar: la barra baja con ⇕ y todo se aparta al arrastrar */
.rxmd-barra.abajo{top:auto;bottom:calc(8px + env(safe-area-inset-bottom))}
.rxmd-prop.arriba{bottom:auto;top:calc(var(--alto-barra,60px) + 16px + env(safe-area-inset-top));max-height:calc(100% - var(--alto-barra,60px) - 24px)}
.rxmd-barra.abajo~.rxmd-prop{bottom:calc(var(--alto-barra,60px) + 16px + env(safe-area-inset-bottom));max-height:calc(100% - var(--alto-barra,60px) - 24px)}
.rxmd-barra.abajo~.rxmd-prop.arriba{bottom:auto;top:calc(8px + env(safe-area-inset-top))}
@media (orientation:landscape){.rxmd-prop{transform:none;left:calc(8px + env(safe-area-inset-left));width:min(400px,46%)}.rxmd-prop.der{left:auto;right:calc(8px + env(safe-area-inset-right))}}
.rxmd-barra{box-sizing:border-box}
@media (orientation:landscape) and (max-height:500px){.rxmd .rxmd-barra{gap:4px;padding:6px;font-size:12px}.rxmd .rxmd-barra button,.rxmd .rxmd-barra select{padding:6px 8px}}
.rxmd.moviendo .rxmd-panel{opacity:.12;pointer-events:none}
/* teclado */
.rxmd-tec{position:absolute;left:0;right:0;bottom:0;pointer-events:auto;background:rgba(10,7,18,.93);border-top:1px solid rgba(255,255,255,.14);padding:8px 6px calc(8px + env(safe-area-inset-bottom));display:grid;gap:6px;transform:translateY(105%);transition:transform .25s cubic-bezier(.2,.8,.2,1)}
.rxmd-tec.ver{transform:none}
/* dentro del visor de REX la pastilla sobra: sus opciones están en el botón ⋯ del visor */
.rxmd.en-visor .rxmd-pill{display:none}
/* celular acostado: paneles y teclado más bajitos para que el juego se siga viendo */
@media (orientation:landscape) and (max-height:500px){
  .rxmd .rxmd-panel{padding:10px;gap:8px;font-size:14px}.rxmd .rxmd-panel.rxmd-menu{padding:env(safe-area-inset-top) 0 env(safe-area-inset-bottom) env(safe-area-inset-left);gap:0}.rxmd .rxmd-panel.rxmd-barra{padding:6px;gap:4px}
  .rxmd .rxmd-tec{gap:4px;padding-top:5px;padding-bottom:calc(5px + env(safe-area-inset-bottom))}.rxmd .rxmd-tec button{min-height:32px;font-size:14px}}
.rxmd-tec .f{display:flex;gap:5px;justify-content:center}
.rxmd-tec button{flex:1 1 0;max-width:56px;min-height:42px;border-radius:9px;border:1px solid rgba(255,255,255,.12);background:rgba(255,255,255,.09);color:#fff;font:600 16px system-ui,sans-serif;padding:0}
.rxmd-tec button.anch{max-width:none;flex:2 1 0;font-size:13px}.rxmd-tec button.esp{flex:6 1 0;max-width:none}
.rxmd-tec button:active,.rxmd-tec button.on{background:var(--c1)}
/* ---- estilos inspirados en los fondos ---- */
.rxmd[data-estilo=agujero]{--c1:#ff9a4d;--c2:#ffd29a;--fondo:rgba(30,16,6,.45);--borde:rgba(255,200,140,.55);--brillo:0 0 16px #ff9a4d,0 0 2px #ffd29a}
.rxmd[data-estilo=agujero] .rxmd-b{background:radial-gradient(circle at 50% 50%,rgba(0,0,0,.65) 42%,rgba(255,154,77,.35) 58%,rgba(30,16,6,.45) 72%)}
.rxmd[data-estilo=quasar]{--c1:#8f86ff;--c2:#e2d9ff;--fondo:rgba(22,16,48,.45);--borde:rgba(199,181,255,.55);--brillo:0 0 18px #c7b5ff}
.rxmd[data-estilo=quasar] .rxmd-b.on{background:radial-gradient(circle,#fff 0,#c7b5ff 30%,rgba(143,134,255,.4) 70%)}
.rxmd[data-estilo=ojo]{--c1:#ff3b2f;--c2:#ff8a6a;--fondo:rgba(20,4,4,.5);--borde:rgba(255,80,60,.6);--brillo:0 0 14px #ff3b2f}
.rxmd[data-estilo=ojo] .rxmd-b{background:repeating-radial-gradient(circle,rgba(255,60,40,.0) 0 3px,rgba(255,60,40,.14) 3px 4px),rgba(20,4,4,.5)}
.rxmd[data-estilo=neon]{--c1:#a77bff;--c2:#3de1ff;--fondo:rgba(8,6,20,.3);--borde:#3de1ff;--brillo:0 0 12px #3de1ff,0 0 24px #a77bff}
.rxmd[data-estilo=neon] .rxmd-b,.rxmd[data-estilo=neon] .rxmd-cruz i,.rxmd[data-estilo=neon] .rxmd-pal{box-shadow:0 0 8px rgba(61,225,255,.6),inset 0 0 8px rgba(167,123,255,.5);text-shadow:0 0 8px #3de1ff}
.rxmd[data-estilo=galaxia]{--c1:#8fb3ff;--c2:#fff;--fondo:rgba(10,12,28,.45);--borde:rgba(220,230,255,.5);--brillo:0 0 14px #b8ccff}
.rxmd[data-estilo=galaxia] .rxmd-b{background:radial-gradient(1px 1px at 30% 30%,#fff,transparent),radial-gradient(1px 1px at 70% 60%,#fff,transparent),radial-gradient(1px 1px at 45% 80%,#cfe0ff,transparent),rgba(10,12,28,.5)}
.rxmd[data-estilo=aurora]{--c1:#3ddc97;--c2:#c07dff;--fondo:rgba(6,20,18,.45);--borde:rgba(110,255,190,.5);--brillo:0 0 16px #3ddc97}
.rxmd[data-estilo=aurora] .rxmd-b{background:linear-gradient(160deg,rgba(61,220,151,.28),rgba(192,125,255,.22) 60%,rgba(6,20,18,.45))}
.rxmd[data-estilo=oceano]{--c1:#3ac8ff;--c2:#7af7ff;--fondo:rgba(4,20,32,.4);--borde:rgba(122,247,255,.5);--brillo:0 0 16px #3ac8ff}
.rxmd[data-estilo=oceano] .rxmd-b{background:radial-gradient(circle at 32% 28%,rgba(255,255,255,.35),transparent 30%),rgba(4,30,48,.4)}
.rxmd[data-estilo=retro]{--c1:#ff4fb8;--c2:#ffd36b;--fondo:rgba(30,6,30,.45);--borde:#ff7ac8;--brillo:0 0 14px #ff4fb8;--texto:#ffe3a0}
.rxmd[data-estilo=retro] .rxmd-b{background:linear-gradient(180deg,rgba(255,211,107,.25),rgba(255,79,184,.3) 55%,rgba(30,6,30,.5) 56%)}
.rxmd[data-estilo=suave]{--c1:#b9a7ff;--c2:#ffb3cf;--fondo:rgba(255,255,255,.22);--borde:rgba(255,255,255,.7);--brillo:0 0 14px #ffb3cf;--texto:#4b3b5e}
.rxmd[data-estilo=pop]{--c1:#ff4fa0;--c2:#ffd23d;--fondo:rgba(255,210,61,.35);--borde:#111;--brillo:4px 4px 0 #111;--texto:#111}
.rxmd[data-estilo=pop] .rxmd-b,.rxmd[data-estilo=pop] .rxmd-cruz i{border-width:3px;box-shadow:4px 4px 0 rgba(0,0,0,.7);background:radial-gradient(rgba(0,0,0,.2) 1px,transparent 1.5px) 0 0/6px 6px,rgba(255,210,61,.5)}
.rxmd[data-estilo=cristal]{--c1:#fff;--c2:#fff;--fondo:rgba(255,255,255,.12);--borde:rgba(255,255,255,.45);--brillo:0 0 14px rgba(255,255,255,.7)}
.rxmd[data-estilo=cristal] .rxmd-b,.rxmd[data-estilo=cristal] .rxmd-cruz i,.rxmd[data-estilo=cristal] .rxmd-pal{backdrop-filter:blur(6px);-webkit-backdrop-filter:blur(6px)}
.rxmd[data-estilo=minimo]{--c1:#fff;--c2:#fff;--fondo:transparent;--borde:rgba(255,255,255,.4);--brillo:0 0 0 2px rgba(255,255,255,.8)}
.rxmd[data-estilo=minimo] .rxmd-b,.rxmd[data-estilo=minimo] .rxmd-cruz i,.rxmd[data-estilo=minimo] .rxmd-pal{box-shadow:none;border-width:1.5px}
@media (prefers-reduced-motion:reduce){.rxmd *{transition:none!important}}
`;
const MUESTRA = { agujero: ["#000", "#ff9a4d"], quasar: ["#2a2160", "#c7b5ff"], ojo: ["#300", "#ff3b2f"], neon: ["#0a0618", "#3de1ff"], galaxia: ["#0a0c1c", "#dfe8ff"], aurora: ["#063", "#c07dff"],
  oceano: ["#04304a", "#7af7ff"], retro: ["#ff4fb8", "#ffd36b"], suave: ["#efe9ff", "#ffb3cf"], pop: ["#ffd23d", "#111"], cristal: ["rgba(255,255,255,.25)", "#fff"], minimo: ["transparent", "#fff"] };

/* ---------- construir ---------- */
let raiz, capa, pill, avisoEl, tecladoEl, menuEl = null, editando = false, sel = null;
const h = (tag, cls, html) => { const e = document.createElement(tag); if (cls) e.className = cls; if (html != null) e.innerHTML = html; return e; };
const esc = t => String(t ?? "").replace(/[&<>"]/g, c => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" }[c]));
function montar() {
  if (raiz) return;
  const st = h("style"); st.textContent = CSS; (document.head || document.documentElement).append(st);
  raiz = h("div", "rxmd"); raiz.setAttribute("aria-hidden", "true");
  capa = h("div"); capa.style.cssText = "position:absolute;top:0;right:0;bottom:0;left:0;pointer-events:none";
  pill = h("div", "rxmd-pill", '<button data-p="menu" aria-label="Mando">🎮</button><button data-p="sig" aria-label="Siguiente configuración">⇄</button><button data-p="tec" aria-label="Teclado">⌨</button>');
  avisoEl = h("div", "rxmd-aviso");
  raiz.append(capa, pill, avisoEl); document.body.append(raiz);
  // Un toque en los botones es solo para los botones: RPG Maker escucha en document y lo tomaba como toque en el mapa.
  ["touchstart", "touchmove", "touchend", "touchcancel", "mousedown", "mousemove", "mouseup", "click", "pointerdown"].forEach(t => raiz.addEventListener(t, e => e.stopPropagation(), { passive: true }));
  pill.addEventListener("click", e => { const b = e.target.closest("[data-p]"); if (!b) return; vibrar(6);
    if (b.dataset.p === "menu") abrirMenu(); else if (b.dataset.p === "sig") siguiente(); else teclado(); });
  // Dentro del visor de REX (iframe) el botón ⋯ del visor ya tiene estas opciones.
  if (root.parent !== root && J.id) raiz.classList.add("en-visor");
  aplicarEstilo(); aplicarCerrado(); dibujar(); vigilar();
}
// El juego cambia de tamaño su lienzo al cargar o al girar: si cambian las franjas, se recolocan los botones.
function vigilarZona() { if (raiz && !editando && W() > H()) { const b = bandas(), f = b ? b.izq + "," + b.der : ""; if (f !== vigilarZona.firma) dibujar(); } }
function aplicarEstilo() { raiz.dataset.estilo = cfg.estilo; raiz.style.setProperty("--op", cfg.opacidad); }
// «Cerrar botones» dura: ningún toque los devuelve y se recuerda por juego.
const cerrado = () => !!cfg.cerrados?.[clave];
function aplicarCerrado() { raiz.classList.toggle("cerrado", cerrado() && !editando); }
function cerrarBotones(si) {
  if (cerrado() !== si) { cfg.cerrados = Object.assign({}, cfg.cerrados, { [clave]: si }); if (!si) delete cfg.cerrados[clave]; guardar(); }
  if (si) soltarTodo(); else despierto();
  aplicarCerrado();
}
const W = () => raiz.clientWidth, H = () => raiz.clientHeight;
const vertical = () => H() > W();
// Centro (en %) corrido lo justo para que el control quepa entero; no cambia lo guardado.
const caber = (v, medida, total) => { const m = Math.min(50, (medida / 2 + 2) / total * 100); return Math.max(m, Math.min(100 - m, v)); };
const escalaPantalla = () => Math.max(.7, Math.min(1.35, Math.min(W(), H()) / 400)) * cfg.escala;

// Celular acostado: si el juego deja franjas negras a los lados, los botones se meten ahí y no lo tapan.
function zonaJuego() {
  let m = null, a = 0;
  document.querySelectorAll("canvas,video").forEach(e => { const r = e.getBoundingClientRect(); if (r.width * r.height > a) { a = r.width * r.height; m = r; } });
  return m && a > W() * H() * .2 ? m : null;
}
function bandas() {
  if (editando || W() <= H()) return null;
  const r = zonaJuego(), c = capa.getBoundingClientRect(); if (!r) return null;
  return { izq: Math.max(0, r.left - c.left), der: Math.max(0, c.right - r.right) };
}
function dibujar() {
  capa.textContent = ""; soltarTodo();
  const sp = escalaPantalla(), bd = bandas(), w = W();
  vigilarZona.firma = bd ? bd.izq + "," + bd.der : "";
  // Cada lado (izquierda / derecha) se mueve en grupo a su franja, encogido igual (hasta 60 %), sin que se pisen.
  const grupo = {};
  if (bd) perfil().forEach(c => {
    if (c.oculto) return;
    const cx = lugar(c, vertical()).x, x = (cfg.zurdo ? 100 - cx : cx) * w / 100, a = c.t * sp * (c.forma === "pildora" ? 1.7 : 1), lado = x < w / 2 ? "izq" : "der";
    const g = grupo[lado] || (grupo[lado] = { min: Infinity, max: -Infinity });
    g.min = Math.min(g.min, x - a / 2); g.max = Math.max(g.max, x + a / 2);
  });
  for (const lado in grupo) {
    const g = grupo[lado], franja = bd[lado], f = Math.min(1, (franja - 12) / (g.max - g.min));
    if (franja < 60 || f < .6) { delete grupo[lado]; continue; }
    g.f = f; g.c = (g.min + g.max) / 2; g.dest = lado === "izq" ? franja / 2 : w - franja / 2;
  }
  const visibles = perfil().filter(c => !c.oculto), flota = visibles.find(c => c.tipo === "palanca") || visibles.find(c => c.tipo === "cruceta");
  perfil().forEach(c => {
    if (c.oculto && !editando) return;
    const p = lugar(c, vertical());
    let s = Math.round(c.t * sp), x = cfg.zurdo ? 100 - p.x : p.x;
    const k = c.forma === "pildora" ? 1.7 : 1, g = bd && grupo[x < 50 ? "izq" : "der"];
    if (g) { s = Math.round(s * g.f); x = (g.dest + (x * w / 100 - g.c) * g.f) / w * 100; }
    let el;
    if (c.tipo === "cruceta") {
      el = h("div", "rxmd-c rxmd-cruz", '<i class="v"></i><i class="h"></i><b class="u">▲</b><b class="d">▼</b><b class="l">◀</b><b class="r">▶</b>');
      el.style.setProperty("--s", s + "px");
    } else if (c.tipo === "palanca") el = h("div", "rxmd-c rxmd-pal", "<u></u>");
    else { el = h("div", "rxmd-c rxmd-b " + (c.forma || "circulo"), esc(c.txt || "")); el.style.fontSize = Math.round(s * (c.forma === "pildora" ? .26 : .34)) + "px"; }
    const ancho = s * k;
    el.style.width = ancho + "px"; el.style.height = s + "px"; el.style.left = caber(x, ancho, w) + "%"; el.style.top = caber(p.y, s, H()) + "%";
    el.dataset.id = c.id; c._el = el;
    let zona = null;
    if (cfg.flotante && !editando && c === flota) {
      zona = h("div", "rxmd-zona"); zona.style.cssText = `position:absolute;pointer-events:auto;touch-action:none;width:44%;height:62%;bottom:0;${x < 50 ? "left" : "right"}:0`;
      capa.prepend(zona); // debajo de los botones
    }
    capa.append(el);
    conectar(el, c, zona);
  });
}

/* ---------- toques (varios dedos a la vez) ---------- */
const DIR = { u: "arriba", d: "abajo", l: "izquierda", r: "derecha" };
// Los RPG caminan en 4 direcciones: una diagonal sin querer hace que el personaje gire a tirones.
const cuatro = () => cfg.dir4 ?? /^rpgmaker/i.test(J.motor || "");
function direcciones(dx, dy, zonaMuerta, antes) {
  const r = Math.hypot(dx, dy); if (r < zonaMuerta) return [];
  if (cuatro()) {
    // Cerca de la diagonal se queda con el eje que ya tenía: así no salta de uno a otro.
    const enY = antes?.some(k => k === "arriba" || k === "abajo"), enX = antes?.length && !enY;
    const vertical = Math.abs(dy) * (enX ? .75 : enY ? 1.33 : 1) > Math.abs(dx);
    return [vertical ? (dy < 0 ? "arriba" : "abajo") : (dx < 0 ? "izquierda" : "derecha")];
  }
  const a = Math.atan2(dy, dx) * 180 / Math.PI, out = [];   // 8 direcciones
  if (a > -157.5 && a < -22.5) out.push("arriba"); if (a > 22.5 && a < 157.5) out.push("abajo");
  if (a > 112.5 || a < -112.5) out.push("izquierda"); if (a > -67.5 && a < 67.5) out.push("derecha");
  return out;
}
function conectar(el, c, zona) {
  const activos = new Map();   // pointerId -> teclas
  const poner = (id, teclas) => {
    const antes = activos.get(id) || [];
    const manda = k => c.tipo !== "boton" && c.dir === "wasd" ? "wasd_" + k : k;
    antes.filter(k => !teclas.includes(k)).forEach(k => subir(manda(k))); teclas.filter(k => !antes.includes(k)).forEach(k => { bajar(manda(k)); vibrar(c.tipo === "boton" ? 10 : 5); });
    activos.set(id, teclas); pintar();
  };
  const pintar = () => {
    const todas = [].concat(...activos.values());
    el.classList.toggle("on", todas.length > 0);
    if (c.tipo === "cruceta") el.querySelectorAll("b").forEach(b => b.classList.toggle("on", todas.includes(DIR[b.className.replace(" on", "")])));
  };
  const leer = e => {
    const r = el.getBoundingClientRect(), cx = r.left + r.width / 2, cy = r.top + r.height / 2, dx = e.clientX - cx, dy = e.clientY - cy;
    if (c.tipo === "cruceta") return direcciones(dx, dy, r.width * .12, activos.get(e.pointerId));
    if (c.tipo === "palanca") {
      const max = r.width * .32, d = Math.min(1, Math.hypot(dx, dy) / max), a = Math.atan2(dy, dx);
      el.querySelector("u").style.transform = `translate(${Math.cos(a) * d * max}px,${Math.sin(a) * d * max}px)`;
      return direcciones(dx, dy, r.width * .14, activos.get(e.pointerId));
    }
    return [c.k];
  };
  // Turbo: pulsa y suelta sola (pasar diálogos, pelear). Fijo: un toque la deja pulsada, otro la suelta.
  let turbo = 0, fija = false;
  const pararTurbo = () => { clearInterval(turbo); turbo = 0; };
  el.addEventListener("pointerdown", e => {
    if (editando) return empezarArrastre(e, c, el);
    e.preventDefault(); el.setPointerCapture?.(e.pointerId); despierto();
    if (c.modo === "fijo" && c.tipo === "boton") { fija = !fija; poner("fija", fija ? [c.k] : []); el.classList.toggle("fija", fija); return vibrar(fija ? 18 : 8); }
    poner(e.pointerId, leer(e));
    if (c.modo === "turbo" && c.tipo === "boton" && !turbo) turbo = setInterval(() => {
      if (!el.isConnected || document.hidden || !activos.get(e.pointerId)?.length) return pararTurbo();
      tecla(c.k, "keyup"); setTimeout(() => presionadas.has(c.k) && tecla(c.k, "keydown"), 60);
    }, 140);
  });
  if (zona) {
    // Palanca flotante: aparece centrada donde cae el dedo y vuelve a su sitio al soltar.
    zona.addEventListener("pointerdown", e => {
      if (activos.size) return;
      e.preventDefault(); zona.setPointerCapture?.(e.pointerId); despierto();
      const r = raiz.getBoundingClientRect(); el.style.left = e.clientX - r.left + "px"; el.style.top = e.clientY - r.top + "px";
      poner(e.pointerId, []);
    });
    zona.addEventListener("pointermove", e => activos.has(e.pointerId) && poner(e.pointerId, leer(e)));
    ["pointerup", "pointercancel", "lostpointercapture"].forEach(t => zona.addEventListener(t, e => { if (!activos.has(e.pointerId)) return; fin(e); el.style.left = casa[0]; el.style.top = casa[1]; }));
  }
  const casa = [el.style.left, el.style.top];
  el.addEventListener("pointermove", e => { if (editando || !activos.has(e.pointerId)) return; if (c.tipo !== "boton") poner(e.pointerId, leer(e)); });
  const fin = e => { if (!activos.has(e.pointerId)) return; poner(e.pointerId, []); activos.delete(e.pointerId); pararTurbo(); pintar();
    if (c.tipo === "palanca") el.querySelector("u").style.transform = ""; };
  ["pointerup", "pointercancel", "lostpointercapture"].forEach(t => el.addEventListener(t, fin));
  el.addEventListener("contextmenu", e => e.preventDefault());
}

/* ---------- no estorbar ---------- */
let tQuieto = 0;
function despierto() { raiz.classList.remove("quieto", "oculto"); clearTimeout(tQuieto); if (cfg.aclarar) tQuieto = setTimeout(() => raiz.classList.add("quieto"), 4000); }
function vigilar() {
  // Con teclado o mando físico se esconden los botones (la pastilla queda para volver a mostrarlos).
  addEventListener("keydown", e => { if (!e.__rex && e.isTrusted && cfg.esconderFisico && !editando && !tecladoEl?.classList.contains("ver")) raiz.classList.add("oculto"); }, true);
  addEventListener("gamepadconnected", () => { if (cfg.esconderFisico) { raiz.classList.add("oculto"); aviso("Mando conectado: botones escondidos"); } });
  // Al quitar el último mando vuelven los botones (antes quedaban escondidos hasta tocar la pantalla).
  addEventListener("gamepaddisconnected", () => { if (!mandosFisicos().length && !editando) { despierto(); aviso("Mando desconectado"); } });
  addEventListener("pointerdown", e => { if (e.pointerType === "touch" && raiz.classList.contains("oculto") && !editando) despierto(); }, true);
  addEventListener("blur", soltarTodo); document.addEventListener("visibilitychange", () => document.hidden && soltarTodo());
  addEventListener("resize", () => { clearTimeout(vigilar.t); vigilar.t = setTimeout(dibujar, 150); });
  setInterval(vigilarZona, 1500);
  despierto();
}
function aviso(t) { avisoEl.textContent = t; avisoEl.classList.add("ver"); clearTimeout(aviso.t); aviso.t = setTimeout(() => avisoEl.classList.remove("ver"), 1600); }

/* ---------- perfiles ---------- */
function usarPerfil(n) { if (!cfg.perfiles[n]) return; nombrePerfil = n; cfg.porJuego[clave] = n; guardar(); dibujar(); aviso(nombre(n)); }
function siguiente() { const l = Object.keys(cfg.perfiles); usarPerfil(l[(l.indexOf(nombrePerfil) + 1) % l.length]); }

/* ---------- menú ---------- */
let veloEl = null, desdeMenu = false, panelAvisado = false;
// El visor tiene que saber si hay algo abierto: así «atrás» cierra esto antes de contar para salir.
function avisarPanel() {
  const a = !!(menuEl || editando || tecladoEl?.classList.contains("ver"));
  if (a === panelAvisado) return;
  panelAvisado = a; try { parent !== root && parent.postMessage({ rex: true, id: J.id, op: "panel", abierto: a }, "*"); } catch (e) {}
}
// Un paso atrás: propiedades → edición (guardando) → menú → teclado.
function atras() {
  if (!raiz) return false;
  if (editando) { if (propEd) seleccionar(null); else terminar(); }
  else if (menuEl) cerrarMenu();
  else if (tecladoEl?.classList.contains("ver")) teclado(false);
  else return false;
  return true;
}
function cerrarMenu() { menuEl?.remove(); veloEl?.remove(); menuEl = veloEl = null; pill.classList.remove("abierta"); avisarPanel(); }
function cruces() {
  const [p, c] = Object.keys(CRUZ).map(t => perfil().some(x => x.tipo === t && !x.oculto));
  return p && c ? "las2" : p ? "palanca" : c ? "cruceta" : "no";
}
function verCruces(q) {
  Object.keys(CRUZ).forEach(t => {
    const si = q === "las2" || q === t, mias = perfil().filter(c => c.tipo === t);
    if (si && !mias.length) nuevaCruz(t, perfil(), cfg.escala);
    mias.forEach(c => { if (si) delete c.oculto; else c.oculto = true; });
  });
  guardar(); dibujar();
}
// Dibujo pequeño de un juego de controles, con sus posiciones reales (pantalla 16:9, todo en %).
function miniatura(l) {
  return '<span class="rxmd-mini">' + l.filter(c => !c.oculto).map(c =>
    `<i class="${c.tipo === "boton" ? esc(c.forma) : c.tipo}" style="left:${+(cfg.zurdo ? 100 - c.x : c.x)}%;top:${+c.y}%;width:${c.t / 7.11 * (c.forma === "pildora" ? 1.7 : 1)}%;height:${c.t / 4}%">${c.tipo === "cruceta" ? "✚" : ""}</i>`).join("") + "</span>";
}
function borrarPerfil(n) {
  if (PERFILES_BASE[n] || !cfg.perfiles[n]) return;
  delete cfg.perfiles[n];
  Object.keys(cfg.porJuego).forEach(j => cfg.porJuego[j] === n && delete cfg.porJuego[j]);
  if (nombrePerfil === n) { nombrePerfil = MOTOR_PERFIL(J.motor); dibujar(); }
  guardar(); aviso("Borrado: " + n);
}
function abrirMenu() {
  if (menuEl) return cerrarMenu();
  if (editando) { desdeMenu = false; terminar(); }
  pill.classList.add("abierta"); teclado(false);
  veloEl = h("div", "rxmd-velo"); veloEl.addEventListener("click", cerrarMenu);
  menuEl = h("div", "rxmd-panel rxmd-menu");
  const enVisor = root.parent !== root && J.id;
  // Fuera del visor (XP/VX) la salida es el ✕ que ya trae la página.
  const salida = () => !enVisor && document.getElementById("salir");
  let porBorrar = null;
  const tarjeta = n => n === porBorrar
    ? `<div class="rxmd-tarj"><div class="conf">¿Borrar «${esc(nombre(n))}»?<div class="fila"><button data-si="${esc(n)}">Sí</button><button data-no>No</button></div></div></div>`
    : `<div class="rxmd-tarj"><button data-perfil="${esc(n)}" aria-pressed="${n === nombrePerfil}">${miniatura(cfg.perfiles[n])}<span>${esc(nombre(n))}</span></button>${PERFILES_BASE[n] ? "" : `<button data-borrarp="${esc(n)}" aria-label="Borrar ${esc(n)}">Borrar</button>`}</div>`;
  const pinta = () => {
    const abiertos = [...menuEl.querySelectorAll("details[open]")].map(d => d.dataset.d), y = menuEl.querySelector(".rxmd-cuerpo")?.scrollTop || 0;
    const mas = (id, titulo, dentro) => `<details data-d="${id}" ${abiertos.includes(id) ? "open" : ""}><summary>${titulo}</summary>${dentro}</details>`;
    const casilla = (k, txt, si) => `<label>${txt} <input type="checkbox" data-c="${k}" ${si ? "checked" : ""}></label>`;
    menuEl.innerHTML = `<div class="rxmd-cab"><button data-m="volver" aria-label="Volver al juego">‹</button><b>Controles</b>${enVisor || salida() ? '<button class="sale" data-m="salir">Salir</button>' : ""}</div>
      <div class="rxmd-cuerpo"><h4>Elige tu mando</h4>
      <div class="rxmd-tarjs">${Object.keys(cfg.perfiles).map(tarjeta).join("")}</div>
      <div class="rxmd-grandes"><button data-m="editar">Mover y cambiar botones</button><button data-m="tec">Teclado</button><button data-m="cerrar">${cerrado() || raiz.classList.contains("oculto") ? "Mostrar botones" : "Esconder botones"}</button></div>
      <label>Tamaño <input type="range" min="60" max="160" value="${Math.round(cfg.escala * 100)}" data-r="esc"></label>
      <label>Transparencia <input type="range" min="15" max="100" value="${Math.round(cfg.opacidad * 100)}" data-r="op"></label>
      ${mas("cruces", "Cruces", `<div class="fila">${[["las2", "Las dos"], ["palanca", "Solo la de movimiento"], ["cruceta", "Solo la normal"], ["no", "Ninguna"]].map(([k, n]) => `<button data-cruces="${k}" aria-pressed="${k === cruces()}">${n}</button>`).join("")}</div>`)}
      ${mas("ver", "Botones que se ven", `<div class="fila">${perfil().filter(c => c.tipo === "boton").map(c => `<label><input type="checkbox" data-ver="${esc(c.id)}" ${c.oculto ? "" : "checked"}> ${esc(c.txt || c.k)}</label>`).join("")}</div>`)}
      ${mas("estilo", "Estilo", `<div class="rxmd-estilos">${ESTILOS.map(([id, n]) => `<button data-est="${id}" aria-pressed="${id === cfg.estilo}" style="--m:${MUESTRA[id][0]};--mb:${MUESTRA[id][1]}"><i></i>${n}</button>`).join("")}</div>`)}
      ${mas("mas", "Más opciones", casilla("dir4", "Solo 4 direcciones (camina derecho)", cuatro()) + casilla("flotante", "Cruz de movimiento donde pongas el dedo", cfg.flotante) +
        casilla("vibrar", "Vibrar al tocar", cfg.vibrar) + casilla("aclarar", "Aclarar si no los tocas", cfg.aclarar) + casilla("esconderFisico", "Esconder con mando o teclado físico", cfg.esconderFisico) + casilla("zurdo", "Modo zurdo (al revés)", cfg.zurdo))}
      </div>`;
    menuEl.querySelector(".rxmd-cuerpo").scrollTop = y;
  };
  pinta(); raiz.append(veloEl, menuEl); avisarPanel();
  menuEl.addEventListener("click", e => {
    const t = q => e.target.closest(q);
    const p = t("[data-perfil]"), s = t("[data-est]"), m = t("[data-m]")?.dataset.m, x = t("[data-cruces]"), b = t("[data-borrarp]"), si = t("[data-si]");
    if (x) { verCruces(x.dataset.cruces); pinta(); }
    else if (b) { porBorrar = b.dataset.borrarp; pinta(); }
    else if (si) { borrarPerfil(si.dataset.si); porBorrar = null; pinta(); }
    else if (t("[data-no]")) { porBorrar = null; pinta(); }
    else if (p) { usarPerfil(p.dataset.perfil); pinta(); }
    else if (s) { cfg.estilo = s.dataset.est; aplicarEstilo(); guardar(); pinta(); }
    else if (m === "volver") cerrarMenu();
    else if (m === "salir") { const x = salida(); cerrarMenu(); if (x) x.click(); else parent.postMessage({ rex: true, id: J.id, op: "salir", preguntar: true }, "*"); }
    else if (m === "editar") { cerrarMenu(); editar(); desdeMenu = true; }
    else if (m === "tec") { cerrarMenu(); teclado(); }
    else if (m === "cerrar") { cerrarMenu();
      if (cerrado() || raiz.classList.contains("oculto")) cerrarBotones(false);
      else { cerrarBotones(true); aviso("Botones escondidos. Vuelven en ⋯ › Controles"); } }
  });
  menuEl.addEventListener("input", e => { const r = e.target.dataset.r; if (r === "op") { cfg.opacidad = e.target.value / 100; aplicarEstilo(); } if (r === "esc") { cfg.escala = e.target.value / 100; dibujar(); } guardar(); });
  menuEl.addEventListener("change", e => { const k = e.target.dataset.c, v = e.target.dataset.ver;
    if (v) { const c = perfil().find(x => x.id === v); if (c) { if (e.target.checked) delete c.oculto; else c.oculto = true; guardar(); dibujar(); pinta(); } }
    if (k) { cfg[k] = e.target.checked; guardar(); if (k === "zurdo" || k === "flotante") { dibujar(); pinta(); } despierto(); } });
}

/* ---------- editar ---------- */
let barraEd, propEd;
const opciones = () => Object.keys(cfg.perfiles).map(n => `<option value="${esc(n)}" ${n === nombrePerfil ? "selected" : ""}>${esc(nombre(n))}</option>`).join("");
const medirBarra = () => raiz.style.setProperty("--alto-barra", barraEd.offsetHeight + "px");
function plegarMas(si) { barraEd.classList.toggle("con-mas", si); barraEd.querySelector("[data-e=masop]").setAttribute("aria-expanded", si); medirBarra(); }
function editar() {
  if (editando) return terminar(); cerrarBotones(false); editando = true; soltarTodo(); cerrarMenu(); raiz.classList.remove("oculto", "quieto"); raiz.classList.add("editando");
  dibujar(); // al editar se ven en su sitio real (sin meterlos en las franjas)
  desdeMenu = false;
  // "Cancelar" deja todo como estaba: todos los juegos de controles, cuál estaba puesto y el de este juego.
  const previo = { perfiles: copiar(cfg.perfiles), nombre: nombrePerfil, juego: cfg.porJuego[clave] };
  barraEd = h("div", "rxmd-panel rxmd-barra");
  barraEd.innerHTML = `<button data-e="cancelar">Cancelar</button><button class="si" data-e="listo">Listo</button><button data-e="mas">Añadir botón</button><button data-e="masop" aria-expanded="false">Más</button>
    <select data-e="perfil">${opciones()}</select>
    <span class="rxmd-extra"><button data-e="cruceta">Añadir cruz</button><button data-e="palanca">Añadir movimiento</button><button data-e="nuevo">Guardar como…</button><button data-e="base">Restaurar</button>
    <button data-e="lado" aria-label="Pasar esta barra al otro lado">⇕</button></span>`;
  raiz.append(barraEd); pill.style.display = "none"; medirBarra(); avisarPanel();
  barraEd.addEventListener("click", e => {
    const a = e.target.closest("[data-e]")?.dataset.e; if (!a || a === "perfil") return;
    if (a === "listo") return terminar();
    if (a === "masop") return plegarMas(!barraEd.classList.contains("con-mas"));
    if (a !== "nuevo") plegarMas(false);
    if (a === "lado") return barraEd.classList.toggle("abajo");
    if (a === "cancelar") {
      cfg.perfiles = previo.perfiles; nombrePerfil = previo.nombre;
      if (previo.juego === undefined) delete cfg.porJuego[clave]; else cfg.porJuego[clave] = previo.juego;
      return terminar("Sin cambios");
    }
    if (a === "mas") { const id = "b" + Date.now().toString(36); perfil().push(B(id, "boton", 50, 50, 60, "z", "Z")); dibujar(); seleccionar(perfil().find(c => c.id === id)); }
    if (CRUZ[a]) { const c = nuevaCruz(a, perfil(), cfg.escala); dibujar(); seleccionar(c); }
    if (a === "base") { cfg.perfiles[nombrePerfil] = JSON.parse(JSON.stringify(PERFILES_BASE[nombrePerfil] || PERFILES_BASE["RPG clásico"])); dibujar(); seleccionar(null); aviso("Restaurado"); }
    if (a === "nuevo") {
      // sin prompt(): el WebView de Android no siempre lo muestra
      const bt = e.target.closest("[data-e]"), inp = h("input"); inp.type = "text"; inp.maxLength = 24; inp.value = nombre(nombrePerfil) + " (mía)"; inp.style.width = "150px";
      const ok = h("button", "si", "OK"); bt.replaceWith(inp, ok); inp.focus(); inp.select();
      ok.onclick = () => { guardarComo(inp.value); inp.replaceWith(bt); ok.remove(); };
    }
  });
  function guardarComo(n) {
      n = String(n || "").trim().slice(0, 24); if (!n) return;
      cfg.perfiles[n] = JSON.parse(JSON.stringify(perfil(), (k, v) => k === "_el" ? undefined : v)); nombrePerfil = n; cfg.porJuego[clave] = n; guardar();
      barraEd.querySelector("select").innerHTML = opciones(); aviso("Guardada: " + n);
  }
  barraEd.querySelector("select").onchange = e => { usarPerfil(e.target.value); seleccionar(null); };
  raiz.addEventListener("pointerdown", fueraEd);
  aviso("Arrastra los botones · toca uno para cambiarlo");
}
function fueraEd(e) { if (e.target === raiz || e.target === capa) seleccionar(null); }
function terminar(msg) {
  editando = false; raiz.classList.remove("editando"); barraEd?.remove(); propEd?.remove(); barraEd = propEd = null; sel = null; pill.style.display = "";
  raiz.removeEventListener("pointerdown", fueraEd); guardar(); dibujar(); despierto(); aviso(msg || "Guardado");
  if (desdeMenu) { desdeMenu = false; abrirMenu(); } else avisarPanel();
}
function empezarArrastre(e, c, el) {
  e.preventDefault(); e.stopPropagation(); seleccionar(c);
  const r = raiz.getBoundingClientRect(), x0 = e.clientX, y0 = e.clientY, vert = vertical(); let movio = false;
  // Se parte de donde se ve (puede estar corrido para caber). En vertical se guarda aparte, en `v`.
  const vx = parseFloat(el.style.left), cx = cfg.zurdo ? 100 - vx : vx, cy = parseFloat(el.style.top);
  const mover = ev => {
    const dx = (ev.clientX - x0) / r.width * 100 * (cfg.zurdo ? -1 : 1), dy = (ev.clientY - y0) / r.height * 100;
    if (Math.abs(dx) + Math.abs(dy) > .5) movio = true;
    if (!movio) return;
    raiz.classList.add("moviendo");
    const p = vert ? c.v || (c.v = { x: c.x, y: c.y }) : c;
    p.x = Math.max(3, Math.min(97, Math.round((cx + dx) * 2) / 2)); p.y = Math.max(4, Math.min(96, Math.round((cy + dy) * 2) / 2));
    el.style.left = caber(cfg.zurdo ? 100 - p.x : p.x, el.offsetWidth, r.width) + "%"; el.style.top = caber(p.y, el.offsetHeight, r.height) + "%";
  };
  const soltar = () => { removeEventListener("pointermove", mover); ["pointerup", "pointercancel"].forEach(t => removeEventListener(t, soltar)); raiz.classList.remove("moviendo"); if (movio) { vibrar(6); seleccionar(c); } };
  addEventListener("pointermove", mover); ["pointerup", "pointercancel"].forEach(t => addEventListener(t, soltar));
}
function seleccionar(c) {
  sel = c; capa.querySelectorAll(".rxmd-c").forEach(x => x.classList.toggle("sel", !!c && x.dataset.id === c.id));
  propEd?.remove(); propEd = null; if (!c) return;
  propEd = h("div", "rxmd-panel rxmd-prop");
  const esBoton = c.tipo === "boton";
  propEd.innerHTML = `<h4>${CRUZ[c.tipo]?.nombre || "Botón"}</h4>
    <label>Tamaño <input type="range" min="32" max="230" value="${c.t}" data-p="t"></label>
    ${esBoton ? `<div class="fila"><input type="text" maxlength="8" value="${esc(c.txt)}" data-p="txt" placeholder="Texto" style="width:90px">
      <select data-p="k">${Object.keys(NOMBRE_TECLA).filter(k => !["arriba", "abajo", "izquierda", "derecha"].includes(k)).map(k => `<option value="${k}" ${k === c.k ? "selected" : ""}>${NOMBRE_TECLA[k]}</option>`).join("")}</select></div>
      <div class="fila">${["circulo", "pildora", "cuadro"].map(f => `<button data-f="${f}" aria-pressed="${c.forma === f}">${{ circulo: "Redondo", pildora: "Alargado", cuadro: "Cuadrado" }[f]}</button>`).join("")}</div>
      <div class="fila">${[["", "Normal"], ["fijo", "Queda pulsado"], ["turbo", "Turbo"]].map(([k, n]) => `<button data-modo="${k}" aria-pressed="${(c.modo || "") === k}">${n}</button>`).join("")}</div>`
      : `<div class="fila">Manda: ${[["", "Flechas"], ["wasd", "WASD"]].map(([k, n]) => `<button data-dir="${k}" aria-pressed="${(c.dir || "") === k}">${n}</button>`).join("")}</div>
      <div class="fila"><button data-cambio>${c.tipo === "cruceta" ? "Cambiar a cruz de movimiento" : "Cambiar a cruz normal"}</button></div>`}
    <div class="fila"><button data-borrar class="sale">Quitar</button></div>`;
  propEd.classList.toggle("arriba", lugar(c, vertical()).y > 50); propEd.classList.toggle("der", (lugar(c, vertical()).x < 50) !== cfg.zurdo);   // al lado contrario del que se toca
  raiz.append(propEd);
  propEd.addEventListener("input", e => { const p = e.target.dataset.p; if (!p) return; c[p] = p === "t" ? +e.target.value : e.target.value; redibujarUno(c); });
  propEd.addEventListener("change", e => { if (e.target.dataset.p === "k") { c.k = e.target.value; if (!c.txt || c.txt.length <= 1) { c.txt = (TECLAS[c.k]?.[0] || c.k).slice(0, 6); propEd.querySelector("[data-p=txt]").value = c.txt; redibujarUno(c); } } });
  propEd.addEventListener("click", e => {
    const f = e.target.closest("[data-f]");
    if (f) { c.forma = f.dataset.f; redibujarUno(c); seleccionar(c); }
    const m = e.target.closest("[data-modo]");
    if (m) { c.modo = m.dataset.modo; seleccionar(c); }
    const d = e.target.closest("[data-dir]");
    if (d) { c.dir = d.dataset.dir; redibujarUno(c); seleccionar(c); }
    if (e.target.closest("[data-cambio]")) { c.tipo = c.tipo === "cruceta" ? "palanca" : "cruceta"; redibujarUno(c); seleccionar(c); }
    if (e.target.closest("[data-borrar]")) { const l = perfil(); l.splice(l.indexOf(c), 1); dibujar(); seleccionar(null); }
  });
}
function redibujarUno(c) { dibujar(); capa.querySelector(`[data-id="${c.id}"]`)?.classList.add("sel"); }

/* ---------- teclado en pantalla ---------- */
const FILAS = [["1", "2", "3", "4", "5", "6", "7", "8", "9", "0"], ["q", "w", "e", "r", "t", "y", "u", "i", "o", "p"], ["a", "s", "d", "f", "g", "h", "j", "k", "l", "ñ"], ["⇧", "z", "x", "c", "v", "b", "n", "m", "⌫"]];
let mayus = false, tilde = false;
function teclado(forzar) {
  if (!tecladoEl) {
    tecladoEl = h("div", "rxmd-tec"); raiz.append(tecladoEl);
    tecladoEl.addEventListener("pointerdown", e => {
      const b = e.target.closest("button"); if (!b) return; e.preventDefault(); vibrar(6); b.classList.add("on"); setTimeout(() => b.classList.remove("on"), 120);
      const v = b.dataset.k;
      if (v === "⇧") { mayus = !mayus; return pintarTec(); }
      if (v === "´") { tilde = !tilde; return pintarTec(); }
      if (v === "cerrar") return teclado(false);
      const esp = { "⌫": "Backspace", "⏎": "Enter", "Esc": "Escape", "Tab": "Tab", "␣": " ", "←": "ArrowLeft", "→": "ArrowRight", "↑": "ArrowUp", "↓": "ArrowDown" }[v];
      if (esp) return escribir(esp, true);
      let ch = v; if (tilde) { ch = { a: "á", e: "é", i: "í", o: "ó", u: "ú", n: "ñ" }[ch] || ch; tilde = false; }
      if (mayus) { ch = ch.toUpperCase(); mayus = false; }
      escribir(ch, false); pintarTec();
    });
  }
  const ver = forzar ?? !tecladoEl.classList.contains("ver");
  if (ver) { cerrarMenu(); pintarTec(); } tecladoEl.classList.toggle("ver", ver); avisarPanel();
}
function pintarTec() {
  tecladoEl.innerHTML = FILAS.map(f => `<div class="f">${f.map(k => `<button data-k="${k}" class="${k.length > 1 || k === "⇧" || k === "⌫" ? "anch" : ""}${k === "⇧" && mayus ? " on" : ""}">${mayus && k.length === 1 ? k.toUpperCase() : k}</button>`).join("")}</div>`).join("") +
    `<div class="f"><button class="anch" data-k="cerrar">▼</button><button class="anch" data-k="Esc">Esc</button><button class="anch${tilde ? " on" : ""}" data-k="´">´</button><button class="esp" data-k="␣">espacio</button><button data-k="←">←</button><button data-k="→">→</button><button class="anch" data-k="⏎">⏎</button></div>`;
}
function escribir(k, especial) {
  const el = document.activeElement, campo = el && (el.tagName === "INPUT" || el.tagName === "TEXTAREA" || el.isContentEditable);
  const code = especial ? (k === " " ? "Space" : k) : (/^[a-z]$/i.test(k) ? "Key" + k.toUpperCase() : /^\d$/.test(k) ? "Digit" + k : "");
  const kc = especial ? ({ Backspace: 8, Enter: 13, Escape: 27, Tab: 9, " ": 32, ArrowLeft: 37, ArrowRight: 39, ArrowUp: 38, ArrowDown: 40 }[k] || 0) : k.toUpperCase().charCodeAt(0);
  const ev = t => { const e = new KeyboardEvent(t, { key: k, code, keyCode: kc, which: kc, charCode: t === "keypress" ? k.charCodeAt(0) : 0, bubbles: true, cancelable: true }); e.__rex = true; return (campo ? el : document).dispatchEvent(e); };
  const ok = ev("keydown"); if (!especial || k === " ") ev("keypress");
  if (campo && ok) {
    if (k === "Backspace") { const s = el.selectionStart ?? el.value.length; if (s > 0) el.setRangeText("", s - 1, s, "end"); }
    else if (!especial || k === " ") el.setRangeText(k, el.selectionStart ?? el.value.length, el.selectionEnd ?? el.value.length, "end");
    el.dispatchEvent(new Event("input", { bubbles: true }));
  }
  setTimeout(() => ev("keyup"), 40);
}

/* ---------- API ---------- */
root.RexMando = {
  atras,
  mostrar() { montar(); cerrarBotones(false); }, ocultar() { montar(); raiz.classList.add("oculto"); },
  editar() { montar(); editar(); }, menu() { montar(); abrirMenu(); }, siguiente() { montar(); siguiente(); }, teclado(v) { montar(); teclado(v); }, perfil(n) { montar(); if (n) usarPerfil(n); return nombrePerfil; },
  perfiles: () => Object.keys(cfg.perfiles), estilo(id) { montar(); if (id) { cfg.estilo = id; aplicarEstilo(); guardar(); } return cfg.estilo; },
  exportar: () => JSON.stringify(cfg, (k, v) => k === "_el" ? undefined : v),
  importar(j) { try { const o = typeof j === "string" ? JSON.parse(j) : j; ponerAlDia(o); Object.assign(cfg, o); const n = cfg.porJuego?.[clave] || nombrePerfil; nombrePerfil = cfg.perfiles[n] ? n : Object.keys(cfg.perfiles)[0]; guardar(); if (raiz) { aplicarEstilo(); aplicarCerrado(); dibujar(); } return true; } catch (e) { return false; } },
  ESTILOS, TECLAS, version: "1.3.0"
};
// En la página propia de XP/VX no hay visor: aquí el «atrás» de Android (MainActivity) cierra primero lo que esté abierto.
if (root.parent === root && !root.REX_ATRAS) root.REX_ATRAS = () => atras() ? "si" : "";
/* ---------- mando físico (Bluetooth/USB) ---------- */
// RPG Maker MV/MZ leen el mando solos. EasyRPG, mkxp-z, Tyrano y juegos HTML no siempre:
// REX lee el mando (Gamepad API) y lo convierte en las mismas teclas que los botones táctiles.
// Si el motor también lo lee, no pasa nada: la tecla y el botón cuentan como uno.
const mandosFisicos = () => { try { return [...(navigator.getGamepads?.() || [])].filter(g => g && g.connected); } catch (e) { return []; } };
const NATIVO = /rpgmaker-m[vz]/i.test(J.motor || "");
const NOVELA = /tyrano|renpy|novela|kirikiri/i.test(J.motor || "");
// Botones del mando estándar: 0 A, 1 B, 2 X, 3 Y, 4 LB, 5 RB, 6 LT, 7 RT, 8 Select, 9 Start, 12-15 cruceta.
const MAPA_MANDO = NOVELA
  ? { 0: "ok", 1: "cancelar", 2: "ctrl", 3: "a", 4: "pagarriba", 5: "pagabajo", 7: "ctrl", 9: "cancelar", 12: "arriba", 13: "abajo", 14: "izquierda", 15: "derecha" }
  : { 0: "ok", 1: "cancelar", 2: "shift", 3: "cancelar", 4: "pagarriba", 5: "pagabajo", 6: "q", 7: "w", 8: "espacio", 9: "cancelar", 12: "arriba", 13: "abajo", 14: "izquierda", 15: "derecha" };
let antes = new Set(), girando = false;
function leerMandos() {
  const ahora = new Set();
  for (const g of mandosFisicos()) {
    g.buttons.forEach((b, i) => { const k = MAPA_MANDO[i]; if (k && (b.pressed || b.value > .5)) ahora.add(k); });
    const [x = 0, y = 0] = g.axes;
    if (y < -.5) ahora.add("arriba"); if (y > .5) ahora.add("abajo"); if (x < -.5) ahora.add("izquierda"); if (x > .5) ahora.add("derecha");
  }
  ahora.forEach(k => !antes.has(k) && bajar(k));
  antes.forEach(k => !ahora.has(k) && subir(k));
  antes = ahora;
  if (mandosFisicos().length && !document.hidden) requestAnimationFrame(leerMandos);
  else { antes.forEach(subir); antes = new Set(); girando = false; }
}
// Solo lee mientras hay un mando (sin mando no gasta nada). El navegador avisa al primer botón.
function puenteMando() { if (NATIVO || girando || !mandosFisicos().length) return; girando = true; requestAnimationFrame(leerMandos); }
if (!NATIVO && navigator.getGamepads) {
  addEventListener("gamepadconnected", puenteMando);
  document.addEventListener("visibilitychange", () => !document.hidden && puenteMando());
}

// La app de afuera (visor) puede mandar órdenes: {rex:true, op:'mando', accion:'editar'|'menu'|'siguiente'|'teclado'|'mostrar'|'ocultar'|'perfil', valor}
addEventListener("message", e => { const d = e.data; if (!d || d.rex !== true || d.op !== "mando" || e.source !== parent || !d.accion) return; const f = root.RexMando[d.accion]; if (typeof f === "function") f(d.valor); });
// Solo en pantallas táctiles (en el PC no sale), salvo que la app lo pida.
const tactil = matchMedia("(pointer: coarse)").matches || navigator.maxTouchPoints > 0 || root.REX_MANDO_SIEMPRE;
if (tactil && root.REX_MANDO !== false) { if (document.body) montar(); else addEventListener("DOMContentLoaded", montar, { once: true }); }
})(window);
