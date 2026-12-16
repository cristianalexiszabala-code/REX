//=============================================================================
// REX_Menu.js  —  Menú de trucos de REX dentro del juego (tecla Insert)
//=============================================================================
/*:
 * @target MZ
 * @plugindesc Menú de REX: pulsa Insert para abrir. Lo instala y lo quita REX.
 * @author REX
 * @help Pulsa Insert dentro del juego. El juego se pausa mientras el menú está abierto.
 * Funciona en RPG Maker MV y MZ. Para quitarlo usa el botón «Quitar menú» en REX.
 */
(() => {
  "use strict";
  const TECLA = 45; // Insert
  const st = { abierto: false, velocidad: 1, paredes: false, encuentros: true, panel: null, pestana: "general", filtro: "" };

  /* ---------- enganches con el motor (solo lo necesario) ---------- */
  const updateScene = SceneManager.updateScene;
  SceneManager.updateScene = function () {
    if (st.abierto) return; // pausa
    for (let i = 0; i < st.velocidad; i++) updateScene.call(this);
  };
  const debugThrough = Game_Player.prototype.isDebugThrough;
  Game_Player.prototype.isDebugThrough = function () { return st.paredes || debugThrough.call(this); };
  const canEncounter = Game_Player.prototype.canEncounter;
  Game_Player.prototype.canEncounter = function () { return st.encuentros && canEncounter.call(this); };

  /* ---------- utilidades ---------- */
  const enPartida = () => typeof $gameParty !== "undefined" && $gameParty && $gameParty.members && $dataSystem;
  const esc = s => String(s ?? "").replace(/[&<>"]/g, c => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" }[c]));
  const aviso = t => { const a = document.createElement("div"); a.className = "rexm-aviso"; a.textContent = t; document.body.appendChild(a); setTimeout(() => a.remove(), 1800); };

  const CSS = `
  #rexm{position:fixed;inset:0;z-index:2147483000;display:grid;place-items:center;background:rgba(8,6,20,.55);backdrop-filter:blur(4px);font:14px/1.4 "Segoe UI",system-ui,sans-serif;color:#eee;animation:rexmIn .18s ease}
  @keyframes rexmIn{from{opacity:0;transform:scale(.97)}to{opacity:1}}
  #rexm .caja{width:min(620px,92vw);max-height:84vh;display:flex;flex-direction:column;background:#151228;border:1px solid #6d5dfc66;border-radius:16px;box-shadow:0 20px 60px #000a,0 0 0 1px #fff1 inset;overflow:hidden}
  #rexm header{display:flex;align-items:center;gap:10px;padding:14px 16px;background:linear-gradient(90deg,#6d5dfc33,transparent)}
  #rexm header b{font-size:16px;flex:1} #rexm header small{opacity:.6}
  #rexm *{box-sizing:border-box} #rexm button,#rexm input{width:auto;margin:0;flex:none;display:inline-block;text-transform:none;letter-spacing:normal}
  #rexm nav{display:flex;flex-direction:row;gap:4px;padding:0 12px 8px;flex-wrap:wrap}
  #rexm nav button,#rexm .b{background:#ffffff12;border:1px solid #ffffff1f;color:inherit;border-radius:9px;padding:6px 12px;cursor:pointer;font:inherit;transition:.15s}
  #rexm nav button:hover,#rexm .b:hover{background:#6d5dfc55} #rexm nav button.on{background:#6d5dfc;border-color:#6d5dfc}
  #rexm .cuerpo{overflow:auto;padding:6px 16px 16px}
  #rexm .fila{display:flex;align-items:center;gap:8px;padding:7px 0;border-bottom:1px solid #ffffff10}
  #rexm .fila span{flex:1;min-width:0;overflow:hidden;text-overflow:ellipsis;white-space:nowrap} #rexm .fila small{opacity:.55;margin-right:6px}
  #rexm input{background:#0009;border:1px solid #ffffff26;color:#fff;border-radius:8px;padding:6px 8px;font:inherit;width:110px}
  #rexm input.buscar{width:100%;display:block;margin:6px 0 8px}
  #rexm .on-off{min-width:74px} #rexm .on-off.si{background:#22c55e55;border-color:#22c55e}
  #rexm .explica{opacity:.6;font-size:12px;margin:4px 0 8px}
  .rexm-aviso{position:fixed;left:50%;bottom:30px;transform:translateX(-50%);z-index:2147483001;background:#6d5dfc;color:#fff;padding:8px 16px;border-radius:10px;font:14px "Segoe UI",sans-serif;box-shadow:0 6px 20px #0008}`;

  /* ---------- pestañas ---------- */
  const PESTANAS = {
    general: () => {
      if (!enPartida()) return `<p class="explica">Empieza o carga una partida para usar los trucos.</p>`;
      const oro = $gameParty.gold();
      return `<p class="explica">Los cambios son en vivo. Guarda la partida en el juego para que queden.</p>
      <div class="fila"><span>💰 Dinero <small>${oro}</small></span><input id="rexOro" type="number" value="${oro}"><button class="b" data-a="oro">Poner</button><button class="b" data-a="oro+">+10 000</button></div>
      <div class="fila"><span>❤ Curar a todo el grupo</span><button class="b" data-a="curar">Curar</button></div>
      <div class="fila"><span>⭐ Subir un nivel a todo el grupo</span><button class="b" data-a="nivel">+1 nivel</button></div>
      <div class="fila"><span>⏩ Velocidad del juego</span>${[1, 2, 3].map(v => `<button class="b on-off ${st.velocidad === v ? "si" : ""}" data-vel="${v}">x${v}</button>`).join("")}</div>
      <div class="fila"><span>🧱 Atravesar paredes</span><button class="b on-off ${st.paredes ? "si" : ""}" data-a="paredes">${st.paredes ? "Sí" : "No"}</button></div>
      <div class="fila"><span>⚔ Combates aleatorios</span><button class="b on-off ${st.encuentros ? "si" : ""}" data-a="encuentros">${st.encuentros ? "Sí" : "No"}</button></div>`;
    },
    objetos: () => {
      if (!enPartida()) return `<p class="explica">Carga una partida primero.</p>`;
      const lista = [["Objeto", $dataItems], ["Arma", $dataWeapons], ["Armadura", $dataArmors]]
        .flatMap(([tipo, d]) => (d || []).filter(x => x && x.name).map(x => ({ tipo, x })))
        .filter(o => !st.filtro || o.x.name.toLowerCase().includes(st.filtro));
      return `<input class="buscar" id="rexFiltro" placeholder="Buscar objeto…" value="${esc(st.filtro)}">` +
        lista.slice(0, 200).map((o, i) => `<div class="fila"><span><small>${o.tipo}</small>${esc(o.x.name)}</span><small>tienes ${$gameParty.numItems(o.x)}</small>
        <button class="b" data-obj="${i}" data-n="1">+1</button><button class="b" data-obj="${i}" data-n="10">+10</button></div>`).join("") +
        (lista.length > 200 ? `<p class="explica">Mostrando 200 de ${lista.length}; escribe para filtrar.</p>` : "");
    },
    variables: () => lista("variables"),
    tecnologias: () => {
      const t = tec();
      if (!t || !t.tecnologias.length) return `<p class="explica">Este juego no tiene tecnologías elegidas. En REX, abre su ficha en la Biblioteca y marca las que quieras (Magpie, Lossless Scaling, RSR…).</p>`;
      return `<p class="explica">Las que eligiste en REX para este juego. Magpie y Lossless Scaling se pueden abrir o cerrar desde aquí; las de AMD se cambian en Adrenalin (Alt+R).</p>` +
        t.tecnologias.map(x => {
          const prog = x.id === "magpie" ? t.magpie : x.id === "lossless" ? t.lossless : null;
          const abierto = prog && corriendo(prog);
          return `<div class="fila"><span>${esc(x.nombre)}</span>${prog ? `<button class="b on-off ${abierto ? "si" : ""}" data-prog="${x.id}">${abierto ? "Abierto" : "Cerrado"}</button>` : `<small>${x.id === "optiscaler" ? "menú con la tecla Inicio" : "en Adrenalin"}</small>`}</div>`;
        }).join("");
    },
    interruptores: () => lista("interruptores"),
  };
  function lista(tipo) {
    if (!enPartida()) return `<p class="explica">Carga una partida primero.</p>`;
    const nombres = tipo === "variables" ? $dataSystem.variables : $dataSystem.switches;
    const filas = [];
    for (let id = 1; id < nombres.length; id++) {
      const n = nombres[id] || "";
      if (!n || (st.filtro && !n.toLowerCase().includes(st.filtro) && String(id) !== st.filtro)) continue;
      if (tipo === "variables") filas.push(`<div class="fila"><span><small>#${id}</small>${esc(n)}</span><input data-var="${id}" value="${esc($gameVariables.value(id))}"></div>`);
      else { const v = $gameSwitches.value(id); filas.push(`<div class="fila"><span><small>#${id}</small>${esc(n)}</span><button class="b on-off ${v ? "si" : ""}" data-sw="${id}">${v ? "Sí" : "No"}</button></div>`); }
      if (filas.length >= 300) break;
    }
    return `<p class="explica">${tipo === "variables" ? "Cambia un número y pulsa Enter. Las variables guardan cosas como el afecto, la misión o los días." : "Los interruptores encienden o apagan sucesos del juego. Cámbialos con cuidado."}</p>
    <input class="buscar" id="rexFiltro" placeholder="Buscar por nombre o número…" value="${esc(st.filtro)}">${filas.join("") || '<p class="explica">Nada con ese nombre.</p>'}`;
  }

  /* ---------- tecnologías (archivo que deja REX al abrir el juego) ---------- */
  const nodo = typeof require === "function";
  function tec() {
    if (!nodo) return null;
    try {
      const path = require("path"), fs = require("fs");
      const base = path.dirname(process.mainModule ? process.mainModule.filename : location.pathname.replace(/^\/([A-Za-z]:)/, "$1"));
      for (const r of ["js/plugins/REX_Menu_tec.json", "www/js/plugins/REX_Menu_tec.json"]) {
        const f = path.join(base, r); if (fs.existsSync(f)) return JSON.parse(fs.readFileSync(f, "utf8"));
      }
    } catch (e) { console.warn("[REX]", e); }
    return null;
  }
  function corriendo(exe) {
    try { const n = require("path").basename(exe).toLowerCase(); return require("child_process").execSync(`tasklist /FI "IMAGENAME eq ${n}" /NH`, { windowsHide: true }).toString().toLowerCase().includes(n); }
    catch { return false; }
  }
  function alternarPrograma(id) {
    const t = tec(); const exe = id === "magpie" ? t?.magpie : t?.lossless; if (!exe) return aviso("No está instalado");
    const cp = require("child_process");
    if (corriendo(exe)) { cp.execSync(`taskkill /IM "${require("path").basename(exe)}"`, { windowsHide: true }); aviso("Cerrado"); }
    else { cp.spawn(exe, [], { detached: true, stdio: "ignore" }).unref(); aviso(id === "magpie" ? "Magpie abierto: pulsa Alt+Mayús+A" : "Lossless Scaling abierto"); }
  }

  /* ---------- panel ---------- */
  let objetosVisibles = [];
  function pintar() {
    const p = st.panel; if (!p) return;
    p.querySelector("nav").innerHTML = [["general", "General"], ["objetos", "Objetos"], ["variables", "Variables"], ["interruptores", "Interruptores"], ["tecnologias", "Tecnologías"]]
      .map(([k, t]) => `<button class="${st.pestana === k ? "on" : ""}" data-tab="${k}">${t}</button>`).join("");
    const c = p.querySelector(".cuerpo");
    c.innerHTML = PESTANAS[st.pestana]();
    if (st.pestana === "objetos" && enPartida()) objetosVisibles = [$dataItems, $dataWeapons, $dataArmors].flatMap(d => (d || []).filter(x => x && x.name)).filter(x => !st.filtro || x.name.toLowerCase().includes(st.filtro));
    const f = c.querySelector("#rexFiltro");
    if (f) { f.oninput = () => { st.filtro = f.value.trim().toLowerCase(); const pos = f.selectionStart; pintar(); const g = st.panel.querySelector("#rexFiltro"); g.focus(); g.setSelectionRange(pos, pos); }; }
  }
  function accion(e) {
    const b = e.target.closest("button, input"); if (!b) return;
    const d = b.dataset;
    if (d.tab) { st.pestana = d.tab; st.filtro = ""; return pintar(); }
    if (d.vel) { st.velocidad = +d.vel; aviso(`Velocidad x${d.vel}`); return pintar(); }
    if (d.prog) { alternarPrograma(d.prog); return setTimeout(pintar, 600); }
    if (d.sw) { const id = +d.sw; $gameSwitches.setValue(id, !$gameSwitches.value(id)); return pintar(); }
    if (d.obj != null && d.n) { const x = objetosVisibles[+d.obj]; if (x) { $gameParty.gainItem(x, +d.n); aviso(`+${d.n} ${x.name}`); } return pintar(); }
    switch (d.a) {
      case "oro": { const v = Math.max(0, parseInt(st.panel.querySelector("#rexOro").value) || 0); $gameParty.gainGold(v - $gameParty.gold()); aviso(`Dinero: ${$gameParty.gold()}`); return pintar(); }
      case "oro+": $gameParty.gainGold(10000); aviso("+10 000"); return pintar();
      case "curar": $gameParty.members().forEach(a => a.recoverAll()); aviso("Grupo curado"); return;
      case "nivel": $gameParty.members().forEach(a => a.changeLevel(a.level + 1, false)); aviso("+1 nivel"); return;
      case "paredes": st.paredes = !st.paredes; return pintar();
      case "encuentros": st.encuentros = !st.encuentros; return pintar();
    }
  }
  function abrir() {
    if (st.panel) return;
    if (!document.getElementById("rexm-css")) { const s = document.createElement("style"); s.id = "rexm-css"; s.textContent = CSS; document.head.appendChild(s); }
    const p = document.createElement("div"); p.id = "rexm";
    p.innerHTML = `<div class="caja"><header><b>⚡ REX · Trucos</b><small>Insert para cerrar</small><button class="b" data-cerrar>✕</button></header><nav></nav><div class="cuerpo"></div></div>`;
    // Que el juego no reciba las teclas ni los clics del menú.
    ["keydown", "keyup", "mousedown", "mouseup", "mousemove", "pointerdown", "pointerup", "touchstart", "touchend", "wheel", "click"].forEach(ev =>
      p.addEventListener(ev, e => {
        if (ev === "keydown" && e.keyCode === TECLA) return;
        e.stopPropagation();
        if (ev === "click") { if (e.target === p || e.target.closest("[data-cerrar]")) return cerrar(); accion(e); }
        if (ev === "keydown" && e.key === "Enter" && e.target.dataset.var) { $gameVariables.setValue(+e.target.dataset.var, isNaN(+e.target.value) ? e.target.value : +e.target.value); aviso("Variable cambiada"); }
        if (ev === "keydown" && e.key === "Escape") cerrar();
      }));
    document.body.appendChild(p); st.panel = p; st.abierto = true; pintar();
  }
  function cerrar() { st.panel?.remove(); st.panel = null; st.abierto = false; Input.clear?.(); TouchInput.clear?.(); }
  document.addEventListener("keydown", e => { if (e.keyCode === TECLA) { e.preventDefault(); st.abierto ? cerrar() : abrir(); } }, true);
  window.REX_MENU = { abrir, cerrar, estado: st };
  /* Pista al empezar: qué tecla abre el menú (8 s, una vez por sesión del juego). */
  setTimeout(() => {
    if (!document.getElementById("rexm-css")) { const s = document.createElement("style"); s.id = "rexm-css"; s.textContent = CSS; document.head.appendChild(s); }
    const a = document.createElement("div"); a.className = "rexm-aviso rexm-pista";
    a.innerHTML = 'REX: pulsa <b style="background:#fff;color:#2a1f6b;border-radius:5px;padding:1px 7px;margin:0 3px">Insert</b> para abrir el menú de trucos';
    document.body.appendChild(a); setTimeout(() => a.remove(), 8000);
  }, 2500);
})();
