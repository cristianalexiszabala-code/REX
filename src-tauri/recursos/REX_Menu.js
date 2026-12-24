//=============================================================================
// REX_Menu.js  —  Menú de trucos de REX dentro del juego (tecla Insert o F7)
// Autor: CAZU · v2 (estable)
//=============================================================================
/*:
 * @target MZ
 * @plugindesc Menú de REX: pulsa Insert (o F7) para abrir. Lo instala y lo quita REX.
 * @author CAZU
 * @help Pulsa Insert o F7 dentro del juego. El juego se pausa mientras el menú está abierto.
 * Funciona en RPG Maker MV (también los muy viejos) y MZ. Para quitarlo usa «Quitar menú» en REX.
 */
// IMPORTANTE: este archivo está escrito en JavaScript antiguo (ES5) a propósito.
// Muchos juegos de RPG Maker MV traen un NW.js viejo (Chromium 41-65) que no entiende
// `?.`, `??`, `=>`, `let`, `catch {` ni `flatMap`: un solo error de sintaxis aquí hacía que
// el juego entero se cerrara al arrancar. REX comprueba esto con una prueba automática.
(function () {
  "use strict";
  if (typeof window === "undefined" || window.REX_MENU) return; // no cargar dos veces

  var TECLAS = { 45: true, 118: true }; // Insert, F7 (portátiles sin Insert)
  var MAX_FILAS = 300;
  var st = { abierto: false, velocidad: 1, paredes: false, encuentros: true, recordar: false, panel: null, pestana: "general", filtro: "", errores: 0 };

  function log(e) { try { console.warn("[REX]", e); } catch (_) { /* nada */ } }

  /* ---------- enganches con el motor (solo lo necesario, y nunca rompen el juego) ---------- */
  function enganchar(obj, nombre, hacer) {
    try {
      if (obj && typeof obj[nombre] === "function") obj[nombre] = hacer(obj[nombre]);
    } catch (e) { log(e); }
  }
  var cambiandoEscena = function () {
    try { return !!(SceneManager.isSceneChanging && SceneManager.isSceneChanging()); } catch (e) { return false; }
  };
  if (typeof SceneManager !== "undefined") {
    enganchar(SceneManager, "updateScene", function (original) {
      return function () {
        if (st.abierto) return; // pausa
        original.call(this);
        // Velocidad x2/x3: repetir solo mientras la escena no esté cambiando
        // (si no, una transición podía ejecutarse dos veces y colgar el juego).
        for (var i = 1; i < st.velocidad; i++) {
          if (cambiandoEscena() || !this._scene) break;
          // Leer las teclas también en cada vuelta: si no, una pulsación contaba dos o tres
          // veces (el cursor saltaba opciones y «Aceptar» confirmaba lo siguiente sin querer).
          if (typeof this.updateInputData === "function") this.updateInputData();
          original.call(this);
        }
      };
    });
  }
  if (typeof Game_Player !== "undefined") {
    enganchar(Game_Player.prototype, "isDebugThrough", function (original) {
      return function () { return st.paredes || original.call(this); };
    });
    enganchar(Game_Player.prototype, "canEncounter", function (original) {
      return function () { return st.encuentros && original.call(this); };
    });
  }

  /* ---------- utilidades ---------- */
  function enPartida() {
    return typeof $gameParty !== "undefined" && $gameParty && typeof $gameParty.members === "function" &&
      typeof $dataSystem !== "undefined" && $dataSystem;
  }
  function esc(s) {
    return String(s === null || s === undefined ? "" : s).replace(/[&<>"]/g, function (c) {
      return { "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" }[c];
    });
  }
  function quitar(n) { if (n && n.parentNode) n.parentNode.removeChild(n); }
  function aviso(t) {
    try {
      var a = document.createElement("div"); a.className = "rexm-aviso"; a.textContent = t;
      document.body.appendChild(a); setTimeout(function () { quitar(a); }, 1800);
    } catch (e) { log(e); }
  }
  function boton(clase, datos, texto) {
    var d = ""; for (var k in datos) d += " data-" + k + '="' + esc(datos[k]) + '"';
    return '<button class="b ' + clase + '"' + d + ">" + texto + "</button>";
  }
  function siNo(v, datos) { return boton("on-off" + (v ? " si" : ""), datos, v ? "Sí" : "No"); }
  function explica(t) { return '<p class="explica">' + t + "</p>"; }

  // CSS sin `inset`, `min()` ni `place-items`: en Chromium viejo esas reglas se
  // ignoraban y el menú salía vacío o de tamaño 0 ("menú en blanco").
  var CSS = [
    "#rexm{position:fixed;top:0;left:0;right:0;bottom:0;z-index:2147483000;display:-webkit-box;display:-webkit-flex;display:flex;-webkit-align-items:center;align-items:center;-webkit-justify-content:center;justify-content:center;background:rgba(8,6,20,.72);font:14px/1.4 'Segoe UI',Arial,sans-serif;color:#eee}",
    "#rexm .caja{width:620px;max-width:92%;max-height:84%;display:-webkit-flex;display:flex;-webkit-flex-direction:column;flex-direction:column;background:#151228;border:1px solid rgba(109,93,252,.45);border-radius:16px;box-shadow:0 20px 60px rgba(0,0,0,.65);overflow:hidden}",
    "#rexm header{display:-webkit-flex;display:flex;-webkit-align-items:center;align-items:center;padding:14px 16px;background:rgba(109,93,252,.18)}",
    "#rexm header b{font-size:16px;-webkit-flex:1;flex:1} #rexm header small{opacity:.6;margin-right:10px}",
    "#rexm *{box-sizing:border-box} #rexm button,#rexm input{width:auto;margin:0;display:inline-block;text-transform:none;letter-spacing:normal;vertical-align:middle}",
    "#rexm nav{padding:0 12px 8px} #rexm nav button{margin:0 4px 4px 0}",
    "#rexm nav button,#rexm .b{background:rgba(255,255,255,.08);border:1px solid rgba(255,255,255,.14);color:#eee;border-radius:9px;padding:6px 12px;cursor:pointer;font:inherit}",
    "#rexm nav button:hover,#rexm .b:hover{background:rgba(109,93,252,.35)} #rexm nav button.on{background:#6d5dfc;border-color:#6d5dfc}",
    "#rexm .cuerpo{overflow:auto;padding:6px 16px 16px;-webkit-flex:1;flex:1;min-height:120px}",
    "#rexm .fila{display:-webkit-flex;display:flex;-webkit-align-items:center;align-items:center;padding:7px 0;border-bottom:1px solid rgba(255,255,255,.06)}",
    "#rexm .fila>*{margin-left:8px} #rexm .fila>span{margin-left:0;-webkit-flex:1;flex:1;min-width:0;overflow:hidden;text-overflow:ellipsis;white-space:nowrap} #rexm .fila small{opacity:.55;margin-right:6px}",
    "#rexm input{background:rgba(0,0,0,.55);border:1px solid rgba(255,255,255,.15);color:#fff;border-radius:8px;padding:6px 8px;font:inherit;width:110px}",
    "#rexm input.buscar{width:100%;display:block;margin:6px 0 8px}",
    "#rexm .on-off{min-width:74px} #rexm .on-off.si{background:rgba(34,197,94,.35);border-color:#22c55e}",
    "#rexm .explica{opacity:.65;font-size:12px;margin:4px 0 8px} #rexm .fallo{color:#ffb3b3;opacity:1}",
    ".rexm-aviso{position:fixed;left:50%;bottom:30px;-webkit-transform:translateX(-50%);transform:translateX(-50%);z-index:2147483001;background:#6d5dfc;color:#fff;padding:8px 16px;border-radius:10px;font:14px 'Segoe UI',Arial,sans-serif;box-shadow:0 6px 20px rgba(0,0,0,.5)}"
  ].join("\n");
  function ponerCss() {
    if (document.getElementById("rexm-css")) return;
    var s = document.createElement("style"); s.id = "rexm-css"; s.textContent = CSS;
    (document.head || document.body).appendChild(s);
  }

  /* ---------- datos ---------- */
  function objetosDelJuego() {
    var out = [], tablas = [["Objeto", window.$dataItems], ["Arma", window.$dataWeapons], ["Armadura", window.$dataArmors]];
    for (var t = 0; t < tablas.length; t++) {
      var d = tablas[t][1] || [];
      for (var i = 0; i < d.length; i++) {
        var x = d[i];
        if (x && x.name && (!st.filtro || String(x.name).toLowerCase().indexOf(st.filtro) >= 0)) out.push({ tipo: tablas[t][0], x: x });
      }
    }
    return out;
  }
  var objetosVisibles = [];

  /* ---------- pestañas ---------- */
  var PESTANAS = {
    general: function () {
      if (!enPartida()) return explica("Empieza o carga una partida para usar los trucos.");
      var oro = $gameParty.gold(), h = explica("Los cambios son en vivo. Guarda la partida en el juego para que queden.");
      h += '<div class="fila"><span>💰 Dinero <small>' + esc(oro) + '</small></span><input id="rexOro" type="number" value="' + esc(oro) + '">' +
        boton("", { a: "oro" }, "Poner") + boton("", { a: "oro+" }, "+10 000") + "</div>";
      h += '<div class="fila"><span>❤ Curar a todo el grupo</span>' + boton("", { a: "curar" }, "Curar") + "</div>";
      h += '<div class="fila"><span>⭐ Subir un nivel a todo el grupo</span>' + boton("", { a: "nivel" }, "+1 nivel") + "</div>";
      h += '<div class="fila"><span>⏩ Velocidad del juego</span>';
      for (var v = 1; v <= 3; v++) h += boton("on-off" + (st.velocidad === v ? " si" : ""), { vel: v }, "x" + v);
      h += "</div>";
      h += '<div class="fila"><span>🧱 Atravesar paredes</span>' + siNo(st.paredes, { a: "paredes" }) + "</div>";
      h += '<div class="fila"><span>⚔ Combates aleatorios</span>' + siNo(st.encuentros, { a: "encuentros" }) + "</div>";
      if (nodo && carpetaPlugins()) h += '<div class="fila"><span>📌 Recordar velocidad, paredes y combates al abrir el juego</span>' + siNo(st.recordar, { a: "recordar" }) + "</div>";
      return h;
    },
    objetos: function () {
      if (!enPartida()) return explica("Carga una partida primero.");
      var lista = objetosDelJuego(), h = buscador("Buscar objeto…");
      objetosVisibles = lista.slice(0, 200);
      for (var i = 0; i < objetosVisibles.length; i++) {
        var o = objetosVisibles[i];
        h += '<div class="fila"><span><small>' + o.tipo + "</small>" + esc(o.x.name) + "</span><small>tienes " + esc($gameParty.numItems(o.x)) + "</small>" +
          boton("", { obj: i, n: 1 }, "+1") + boton("", { obj: i, n: 10 }, "+10") + "</div>";
      }
      if (lista.length > 200) h += explica("Mostrando 200 de " + lista.length + "; escribe para filtrar.");
      if (!lista.length) h += explica("Nada con ese nombre.");
      return h;
    },
    variables: function () { return lista("variables"); },
    interruptores: function () { return lista("interruptores"); },
    tecnologias: function () {
      var t = tec();
      if (!t || !t.tecnologias || !t.tecnologias.length) return explica("Este juego no tiene tecnologías elegidas. En REX, abre su ficha en la Biblioteca y marca las que quieras (Magpie, Lossless Scaling, RSR…).");
      var h = explica("Las que eligiste en REX para este juego. Magpie y Lossless Scaling se pueden abrir o cerrar desde aquí; las de AMD se cambian en Adrenalin (Alt+R).");
      for (var i = 0; i < t.tecnologias.length; i++) {
        var x = t.tecnologias[i], prog = x.id === "magpie" ? t.magpie : x.id === "lossless" ? t.lossless : null;
        var abierto = prog && procesosAbiertos[base(prog)];
        h += '<div class="fila"><span>' + esc(x.nombre) + "</span>" +
          (prog ? boton("on-off" + (abierto ? " si" : ""), { prog: x.id }, abierto ? "Abierto" : "Cerrado")
            : "<small>" + (x.id === "optiscaler" ? "menú con la tecla Inicio" : "en Adrenalin") + "</small>") + "</div>";
      }
      return h;
    }
  };
  function buscador(ph) { return '<input class="buscar" id="rexFiltro" placeholder="' + ph + '" value="' + esc(st.filtro) + '">'; }
  function lista(tipo) {
    if (!enPartida()) return explica("Carga una partida primero.");
    var nombres = (tipo === "variables" ? $dataSystem.variables : $dataSystem.switches) || [];
    var filas = [];
    for (var id = 1; id < nombres.length && filas.length < MAX_FILAS; id++) {
      var n = nombres[id] || "";
      if ((!n && String(id) !== st.filtro) || (st.filtro && String(n).toLowerCase().indexOf(st.filtro) < 0 && String(id) !== st.filtro)) continue;
      if (tipo === "variables") filas.push('<div class="fila"><span><small>#' + id + "</small>" + esc(n) + '</span><input data-var="' + id + '" value="' + esc($gameVariables.value(id)) + '"></div>');
      else filas.push('<div class="fila"><span><small>#' + id + "</small>" + esc(n) + "</span>" + siNo($gameSwitches.value(id), { sw: id }) + "</div>");
    }
    return explica(tipo === "variables" ? "Cambia un número y pulsa Enter. Las variables guardan cosas como el afecto, la misión o los días." : "Los interruptores encienden o apagan sucesos del juego. Cámbialos con cuidado.") +
      buscador("Buscar por nombre o número…") + (filas.join("") || explica("Nada con ese nombre."));
  }

  /* ---------- tecnologías (archivo que deja REX al abrir el juego) ---------- */
  var nodo = typeof require === "function";
  var procesosAbiertos = {};
  function base(exe) { return String(exe).split(/[\\/]/).pop().toLowerCase(); }
  // Carpeta js/plugins donde está este menú (MV la tiene dentro de www/).
  function carpetaPlugins() {
    if (!nodo) return null;
    try {
      var path = require("path"), fs = require("fs");
      var raiz = path.dirname(process.mainModule ? process.mainModule.filename : decodeURIComponent(location.pathname).replace(/^\/([A-Za-z]:)/, "$1"));
      var rutas = ["js/plugins", "www/js/plugins"];
      for (var i = 0; i < rutas.length; i++) {
        var d = path.join(raiz, rutas[i]);
        if (fs.existsSync(path.join(d, "REX_Menu.js"))) return d;
      }
    } catch (e) { log(e); }
    return null;
  }
  function leerJson(nombre) {
    var d = carpetaPlugins(); if (!d) return null;
    try {
      var f = require("path").join(d, nombre), fs = require("fs");
      if (fs.existsSync(f)) return JSON.parse(String(fs.readFileSync(f, "utf8")).replace(/^\uFEFF/, ""));
    } catch (e) { log(e); }
    return null;
  }
  function tec() { return leerJson("REX_Menu_tec.json"); }
  /* Cheats recordados por juego (REX_Menu_cheats.json, junto al menú). REX también lo cambia desde la ficha. */
  var CHEATS = "REX_Menu_cheats.json";
  function guardarCheats() {
    var d = carpetaPlugins(); if (!d) return;
    try {
      var previo = leerJson(CHEATS) || {};
      previo.recordar = st.recordar; previo.velocidad = st.velocidad; previo.paredes = st.paredes; previo.encuentros = st.encuentros;
      require("fs").writeFileSync(require("path").join(d, CHEATS), JSON.stringify(previo, null, 2));
    } catch (e) { log(e); }
  }
  var recordados = leerJson(CHEATS);
  if (recordados) {
    st.recordar = recordados.recordar === true;
    if (st.recordar) {
      var vel = +recordados.velocidad;
      st.velocidad = vel >= 1 && vel <= 3 ? vel : 1;
      st.paredes = recordados.paredes === true;
      st.encuentros = recordados.encuentros !== false;
    }
  }
  // Antes se llamaba a `tasklist` de forma síncrona en cada repintado: el juego se congelaba
  // ~0,3 s cada vez. Ahora es asíncrono y se repinta cuando llega la respuesta.
  function revisarProcesos() {
    var t = tec(); if (!t || !nodo) return;
    try {
      require("child_process").exec("tasklist /NH /FO CSV", { windowsHide: true }, function (err, salida) {
        if (err) return;
        var txt = String(salida).toLowerCase(), nuevo = {};
        [t.magpie, t.lossless].forEach(function (p) { if (p) nuevo[base(p)] = txt.indexOf('"' + base(p) + '"') >= 0; });
        procesosAbiertos = nuevo;
        if (st.panel && st.pestana === "tecnologias") pintar();
      });
    } catch (e) { log(e); }
  }
  function alternarPrograma(id) {
    var t = tec() || {}, exe = id === "magpie" ? t.magpie : t.lossless;
    if (!exe) return aviso("No está instalado");
    try {
      var cp = require("child_process");
      if (procesosAbiertos[base(exe)]) { cp.exec('taskkill /IM "' + base(exe) + '"', { windowsHide: true }); aviso("Cerrado"); }
      else { cp.spawn(exe, [], { detached: true, stdio: "ignore" }).unref(); aviso(id === "magpie" ? "Magpie abierto: pulsa Alt+Mayús+A" : "Lossless Scaling abierto"); }
    } catch (e) { log(e); aviso("No pude: " + e.message); }
    setTimeout(revisarProcesos, 800);
  }

  /* ---------- panel ---------- */
  var NOMBRES = [["general", "General"], ["objetos", "Objetos"], ["variables", "Variables"], ["interruptores", "Interruptores"], ["tecnologias", "Tecnologías"]];
  function pintar() {
    var p = st.panel; if (!p) return;
    var nav = "";
    for (var i = 0; i < NOMBRES.length; i++) nav += '<button class="' + (st.pestana === NOMBRES[i][0] ? "on" : "") + '" data-tab="' + NOMBRES[i][0] + '">' + NOMBRES[i][1] + "</button>";
    p.querySelector("nav").innerHTML = nav;
    var c = p.querySelector(".cuerpo"), html;
    // Una pestaña que falla ya no deja el menú en blanco: muestra qué pasó.
    try { html = (PESTANAS[st.pestana] || PESTANAS.general)(); }
    catch (e) {
      log(e); st.errores++;
      html = '<p class="explica fallo">Esta pestaña no se pudo mostrar en este juego (' + esc(e && e.message) + "). Las demás siguen funcionando.</p>";
    }
    c.innerHTML = html || explica("Nada que mostrar aquí.");
    var f = c.querySelector("#rexFiltro");
    if (f) f.oninput = function () {
      st.filtro = f.value.replace(/^\s+|\s+$/g, "").toLowerCase();
      var pos = f.selectionStart; pintar();
      var g = st.panel && st.panel.querySelector("#rexFiltro");
      if (g) { g.focus(); try { g.setSelectionRange(pos, pos); } catch (_) { /* nada */ } }
    };
  }
  function seguro(fn) { try { fn(); } catch (e) { log(e); aviso("No se pudo: " + (e && e.message)); } }
  function accion(e) {
    var b = e.target; while (b && b !== st.panel && b.tagName !== "BUTTON") b = b.parentNode;
    if (!b || b === st.panel) return;
    var d = b.dataset || {};
    if (d.tab) { st.pestana = d.tab; st.filtro = ""; if (d.tab === "tecnologias") revisarProcesos(); return pintar(); }
    if (d.vel) { st.velocidad = +d.vel; aviso("Velocidad x" + d.vel); if (st.recordar) guardarCheats(); return pintar(); }
    if (d.prog) return alternarPrograma(d.prog);
    var repintar = true;
    seguro(function () {
      if (d.sw) { var id = +d.sw; $gameSwitches.setValue(id, !$gameSwitches.value(id)); }
      else if (d.obj !== undefined && d.n) { var x = objetosVisibles[+d.obj]; if (x) { $gameParty.gainItem(x.x, +d.n); aviso("+" + d.n + " " + x.x.name); } }
      else switch (d.a) {
        case "oro": {
          var campo = st.panel.querySelector("#rexOro"), v = Math.max(0, parseInt(campo && campo.value, 10) || 0);
          $gameParty.gainGold(v - $gameParty.gold()); aviso("Dinero: " + $gameParty.gold()); break;
        }
        case "oro+": $gameParty.gainGold(10000); aviso("+10 000"); break;
        case "curar": $gameParty.members().forEach(function (a) { a.recoverAll(); }); aviso("Grupo curado"); repintar = false; break;
        case "nivel":
          $gameParty.members().forEach(function (a) {
            var tope = typeof a.maxLevel === "function" ? a.maxLevel() : 99;
            if (a.level < tope) a.changeLevel(a.level + 1, false);
          });
          aviso("+1 nivel"); repintar = false; break;
        case "paredes": st.paredes = !st.paredes; if (st.recordar) guardarCheats(); break;
        case "encuentros": st.encuentros = !st.encuentros; if (st.recordar) guardarCheats(); break;
        case "recordar": st.recordar = !st.recordar; guardarCheats(); aviso(st.recordar ? "REX los pondrá solos la próxima vez" : "Ya no se recuerdan"); break;
        default: repintar = false;
      }
    });
    if (repintar) pintar();
  }
  function ponerVariable(campo) {
    seguro(function () {
      var txt = campo.value, num = Number(txt);
      // Solo números: escribir texto en una variable numérica rompía algunos juegos.
      if (txt === "" || isNaN(num)) return aviso("Escribe un número");
      $gameVariables.setValue(+campo.getAttribute("data-var"), num); aviso("Variable cambiada");
    });
  }
  var EVENTOS = ["keydown", "keyup", "keypress", "mousedown", "mouseup", "mousemove", "pointerdown", "pointerup", "touchstart", "touchend", "wheel", "click"];
  function abrir() {
    if (st.panel || !document.body) return;
    ponerCss();
    var p = document.createElement("div"); p.id = "rexm";
    p.innerHTML = '<div class="caja"><header><b>⚡ REX · Trucos</b><small>Insert o F7 para cerrar</small>' + boton("", { cerrar: 1 }, "✕") + '</header><nav></nav><div class="cuerpo"></div></div>';
    // Que el juego no reciba las teclas ni los clics del menú.
    EVENTOS.forEach(function (ev) {
      p.addEventListener(ev, function (e) {
        if ((ev === "keydown" || ev === "keyup") && TECLAS[e.keyCode]) return;
        e.stopPropagation();
        if (ev === "click") {
          var t = e.target;
          while (t && t !== p && !(t.getAttribute && t.getAttribute("data-cerrar"))) t = t.parentNode;
          if (e.target === p || (t && t !== p)) return cerrar();
          accion(e);
        }
        if (ev === "keydown" && e.keyCode === 13 && e.target.getAttribute && e.target.getAttribute("data-var")) ponerVariable(e.target);
        if (ev === "keydown" && e.keyCode === 27) cerrar();
      });
    });
    document.body.appendChild(p); st.panel = p; st.abierto = true;
    pintar();
  }
  function cerrar() {
    quitar(st.panel); st.panel = null; st.abierto = false;
    try { if (typeof Input !== "undefined" && Input.clear) Input.clear(); } catch (e) { log(e); }
    try { if (typeof TouchInput !== "undefined" && TouchInput.clear) TouchInput.clear(); } catch (e) { log(e); }
  }
  document.addEventListener("keydown", function (e) {
    if (!TECLAS[e.keyCode] || e.repeat) return;
    e.preventDefault(); e.stopPropagation();
    try { if (st.abierto) cerrar(); else abrir(); } catch (err) { log(err); cerrar(); }
  }, true);
  window.REX_MENU = { abrir: abrir, cerrar: cerrar, estado: st, version: 2 };

  /* Pista al empezar: qué tecla abre el menú (8 s, una vez por sesión del juego). */
  setTimeout(function () {
    try {
      if (!document.body) return;
      ponerCss();
      var a = document.createElement("div"); a.className = "rexm-aviso";
      a.innerHTML = 'REX: pulsa <b style="background:#fff;color:#2a1f6b;border-radius:5px;padding:1px 7px;margin:0 3px">Insert</b> o <b style="background:#fff;color:#2a1f6b;border-radius:5px;padding:1px 7px;margin:0 3px">F7</b> para abrir el menú de trucos' + (st.recordar ? " · cheats recordados puestos" : "");
      document.body.appendChild(a); setTimeout(function () { quitar(a); }, 8000);
    } catch (e) { log(e); }
  }, 2500);
})();
