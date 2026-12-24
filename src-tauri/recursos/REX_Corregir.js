//=============================================================================
// REX_Corregir.js  —  Corregir la traducción mientras juegas (tecla F8)
// Autor: CAZU
//=============================================================================
/*:
 * @target MZ
 * @plugindesc REX: pulsa F8 para corregir la frase que ves. Lo pone y lo quita REX.
 * @author CAZU
 * @help Lo corregido se guarda en js/plugins/REX_correcciones.json y REX lo recuerda.
 */
// En JavaScript antiguo (ES5) a propósito: ver REX_Menu.js. Todo va dentro de try: nunca cierra el juego.
(function () {
  "use strict";
  if (typeof window === "undefined" || window.REX_CORREGIR || typeof require !== "function") return;

  var AJ = /*REX_AJUSTES*/{};
  var TECLA = AJ.tecla || { c: 119, n: "F8" };
  var HECHAS = "REX_correcciones.json", MAPA = "REX_Corregir_textos.json";
  var MAX_RENGLONES = 12, MAX_GUARDADOS = 60, MAX_FILAS = 40;
  var fs, path, carpeta = null;

  function log(e) { try { console.warn("[REX]", e); } catch (_) { /* nada */ } }

  try {
    fs = require("fs"); path = require("path");
    var raiz = path.dirname(process.mainModule ? process.mainModule.filename : decodeURIComponent(location.pathname).replace(/^\/([A-Za-z]:)/, "$1"));
    var rutas = ["js/plugins", "www/js/plugins"];
    for (var r = 0; r < rutas.length && !carpeta; r++) {
      var d = path.join(raiz, rutas[r]);
      if (fs.existsSync(path.join(d, "REX_Corregir.js"))) carpeta = d;
    }
  } catch (e) { log(e); }
  if (!carpeta) return;

  function leerJson(nombre) {
    try {
      var f = path.join(carpeta, nombre);
      if (fs.existsSync(f)) return JSON.parse(String(fs.readFileSync(f, "utf8")).replace(/^\uFEFF/, ""));
    } catch (e) { log(e); }
    return null;
  }
  // REX reparte las frases en renglones: se comparan sin espacios ni saltos.
  function clave(s) { return String(s).replace(/\s+/g, ""); }
  function propia(o, k) { return Object.prototype.hasOwnProperty.call(o, k); }

  /* ---------- lo ya corregido (se lee al arrancar: es pequeño) ---------- */
  var vivo = {}, cuantas = 0;
  function cargarVivo(datos) {
    vivo = {}; cuantas = 0;
    var lista = datos && datos.lista;
    for (var i = 0; lista && i < lista.length; i++) {
      var c = lista[i];
      if (c && typeof c.a === "string" && typeof c.t === "string" && c.t && c.t !== c.a) { vivo[clave(c.a)] = c.t; cuantas++; }
    }
  }
  cargarVivo(leerJson(HECHAS));

  // Recorre los renglones y junta los que formen una frase conocida (del más largo al más corto).
  function segmentar(texto, dic) {
    var renglones = String(texto).split("\n"), salida = [], i = 0;
    while (i < renglones.length) {
      var hasta = i + MAX_RENGLONES;
      if (hasta > renglones.length) hasta = renglones.length;
      var hallado = false;
      // La caja de nombre (\n<Nombre>) no es parte de la frase: se aparta y se vuelve a poner.
      var caja = /^\\n[clrs]?<([^<>]*)>/i.exec(renglones[i]), pre = caja ? caja[0] : "", nombre = caja ? caja[1] : "";
      var primero = renglones[i].slice(pre.length);
      for (var j = hasta; j > i && !hallado; j--) {
        var k = clave([primero].concat(renglones.slice(i + 1, j)).join(""));
        if (k && propia(dic, k)) { salida.push({ valor: dic[k], pre: pre, nombre: nombre }); i = j; hallado = true; }
      }
      if (!hallado) { salida.push({ renglon: renglones[i], nombre: nombre }); i++; }
    }
    return salida;
  }
  function corregido(texto) {
    if (!cuantas || typeof texto !== "string" || !texto) return texto;
    try {
      var partes = segmentar(texto, vivo), hubo = false, v = [];
      for (var i = 0; i < partes.length; i++) {
        var p = partes[i], t = p.valor !== undefined ? (p.pre || "") + p.valor : p.renglon;
        if (p.valor !== undefined) hubo = true;
        if (p.nombre && propia(vivo, clave(p.nombre))) { t = t.replace("<" + p.nombre + ">", function () { return "<" + vivo[clave(p.nombre)] + ">"; }); hubo = true; }
        v.push(t);
      }
      return hubo ? v.join("\n") : texto;
    } catch (e) { log(e); return texto; }
  }

  /* ---------- enganches ---------- */
  var st = { abierto: false, panel: null, mensaje: "", filas: [], mapa: null, origen: "", destino: "", avisado: "" };
  function enganchar(obj, nombre, hacer) {
    try { if (obj && typeof obj[nombre] === "function") obj[nombre] = hacer(obj[nombre]); } catch (e) { log(e); }
  }
  if (typeof Game_Message !== "undefined") {
    enganchar(Game_Message.prototype, "allText", function (original) {
      return function () {
        var t = original.apply(this, arguments);
        if (t) st.mensaje = t;
        return corregido(t);
      };
    });
    enganchar(Game_Message.prototype, "choices", function (original) {
      return function () {
        var v = original.apply(this, arguments);
        if (!cuantas || !v || !v.length) return v;
        var copia = [], hubo = false;
        for (var i = 0; i < v.length; i++) { copia.push(corregido(v[i])); if (copia[i] !== v[i]) hubo = true; }
        return hubo ? copia : v;
      };
    });
  }
  function anotar(win, texto) {
    try {
      if (typeof texto !== "string" || !texto) return;
      var v = win._rexTextos || (win._rexTextos = []);
      if (v.indexOf(texto) >= 0) return;
      v.push(texto);
      if (v.length > MAX_GUARDADOS) v.shift();
    } catch (e) { log(e); }
  }
  if (typeof Window_Base !== "undefined") {
    ["drawText", "drawTextEx"].forEach(function (n) {
      enganchar(Window_Base.prototype, n, function (original) {
        return function (texto) {
          anotar(this, texto);
          var args = Array.prototype.slice.call(arguments);
          args[0] = corregido(texto);
          return original.apply(this, args);
        };
      });
    });
  }
  if (typeof SceneManager !== "undefined") {
    enganchar(SceneManager, "updateScene", function (original) {
      return function () { if (!st.abierto) return original.apply(this, arguments); };
    });
  }

  /* ---------- qué frases hay en pantalla ---------- */
  function cargarMapa() {
    var datos = leerJson(MAPA);
    if (!datos || !datos.pares) return false;
    var m = {};
    for (var i = 0; i < datos.pares.length; i++) {
      var o = datos.pares[i][0], a = datos.pares[i][1] || o, k = clave(a);
      if (!k) continue;
      if (!propia(m, k)) m[k] = { a: a, os: [] };
      if (m[k].os.indexOf(o) < 0) m[k].os.push(o);
    }
    st.mapa = m; st.origen = datos.origen; st.destino = datos.destino;
    return true;
  }
  function ventanasVisibles() {
    var v = [];
    (function ir(n, hondo) {
      if (!n || n.visible === false || hondo > 6) return;
      if (n._rexTextos && !(typeof n.openness === "number" && n.openness <= 0)) v.push(n);
      var h = n.children;
      for (var i = 0; h && i < h.length; i++) ir(h[i], hondo + 1);
    })(SceneManager._scene, 0);
    return v;
  }
  function buscarFrases() {
    var filas = [], vistas = {};
    function sumar(texto) {
      if (!texto) return;
      var partes = segmentar(texto, st.mapa);
      for (var i = 0; i < partes.length && filas.length < MAX_FILAS; i++) {
        var n = partes[i].nombre;
        [n && propia(st.mapa, clave(n)) ? st.mapa[clave(n)] : null, partes[i].valor].forEach(function (f) {
          if (f && !propia(vistas, clave(f.a))) { vistas[clave(f.a)] = 1; filas.push(f); }
        });
      }
    }
    try { sumar(($gameMessage && $gameMessage.hasText() && st.mensaje) || st.mensaje); } catch (e) { log(e); }
    try {
      if ($gameMessage.isChoice()) {
        var op = $gameMessage._choices;
        for (var i = 0; i < op.length; i++) sumar(op[i]);
      }
    } catch (e) { log(e); }
    try {
      var w = ventanasVisibles();
      for (var j = 0; j < w.length; j++) for (var k = 0; k < w[j]._rexTextos.length; k++) sumar(w[j]._rexTextos[k]);
    } catch (e) { log(e); }
    return filas;
  }

  /* ---------- guardar ---------- */
  function codigos(t) { return String(t).match(/\\[A-Za-z]+(\[[^\]]*\])?|\\[{}$.|!<>^\\]/g) || []; }
  function faltan(antes, ahora) {
    var quedan = codigos(ahora), v = codigos(antes), no = [];
    for (var i = 0; i < v.length; i++) {
      var p = quedan.indexOf(v[i]);
      if (p < 0) no.push(v[i]); else quedan.splice(p, 1);
    }
    return no;
  }
  // t = null: volver a como estaba. Se anota (t = a) por si REX ya había guardado la corrección en su memoria.
  function escribir(f, t) {
    var destino = path.join(carpeta, HECHAS), previo = leerJson(HECHAS);
    if (!previo && fs.existsSync(destino)) fs.writeFileSync(destino + ".bak", fs.readFileSync(destino));
    var lista = (previo && previo.lista) || [], v = [], k = clave(f.a);
    for (var i = 0; i < lista.length; i++) {
      if (f.os.indexOf(lista[i].o) < 0 && clave(lista[i].a) !== k) v.push(lista[i]);
    }
    for (var j = 0; j < f.os.length; j++) v.push({ o: f.os[j], a: f.a, t: t === null ? f.a : t });
    var datos = { origen: st.origen, destino: st.destino, lista: v };
    fs.writeFileSync(destino + ".tmp", JSON.stringify(datos, null, 1));
    fs.renameSync(destino + ".tmp", destino);
    cargarVivo(datos);
  }
  function repintarJuego(f) {
    try {
      var s = SceneManager._scene, w = s && s._messageWindow;
      if (w && $gameMessage.hasText() && (!w.isOpen || w.isOpen())) { w.pause = false; w._waitCount = 0; w.startMessage(); }
      if (w && w._choiceWindow && $gameMessage.isChoice() && w._choiceWindow.active) w._choiceWindow.refresh();
      var v = ventanasVisibles();
      for (var i = 0; i < v.length; i++) {
        if (v[i] === w || typeof v[i].refresh !== "function") continue;
        for (var j = 0; j < v[i]._rexTextos.length; j++) {
          if (clave(v[i]._rexTextos[j]) === clave(f.a)) { v[i].refresh(); break; }
        }
      }
    } catch (e) { log(e); }
  }

  /* ---------- panel ---------- */
  function ingles() { return st.destino !== "es" && st.destino !== "pt"; }
  function tx(es, en) { return ingles() ? en : es; }
  function actual(f) { var k = clave(f.a); return propia(vivo, k) ? vivo[k] : f.a; }
  function nuevo(tipo, clase, texto) {
    var n = document.createElement(tipo);
    if (clase) n.className = clase;
    if (texto !== undefined) n.textContent = texto;
    return n;
  }
  var CSS = "#rexc{position:fixed;left:0;top:0;right:0;bottom:0;z-index:100000;background:rgba(5,4,14,.66);display:flex;align-items:center;justify-content:center;font:15px/1.4 Segoe UI,Arial,sans-serif;color:#eee}" +
    "#rexc .caja{width:92%;max-width:640px;max-height:90%;display:flex;flex-direction:column;background:#17132e;border:1px solid #5b4bc4;border-radius:14px;box-shadow:0 18px 60px #000}" +
    "#rexc header{display:flex;align-items:center;padding:10px 14px;border-bottom:1px solid #322a63}#rexc header b{flex:1}#rexc header small{color:#a9a0d8;margin-right:10px}" +
    "#rexc .cuerpo{overflow:auto;padding:10px 14px}#rexc .fila{background:#201a40;border-radius:10px;padding:10px;margin-bottom:10px}" +
    "#rexc .orig{color:#a9a0d8;white-space:pre-wrap;word-break:break-word;user-select:text}" +
    "#rexc textarea{width:100%;box-sizing:border-box;min-height:52px;margin:6px 0;background:#0f0c22;color:#fff;border:1px solid #4a3fa0;border-radius:8px;padding:7px;font:inherit;user-select:text;-webkit-user-select:text;resize:vertical}" +
    "#rexc button{background:#5b4bc4;color:#fff;border:0;border-radius:8px;padding:7px 14px;margin-right:8px;font:inherit;cursor:pointer}#rexc button.gris{background:#342c66}" +
    "#rexc .estado{color:#ffd479}#rexc .nota{color:#a9a0d8;margin:0 0 10px}";
  function ponerCss() {
    if (document.getElementById("rexc-css")) return;
    var s = nuevo("style", "", CSS); s.id = "rexc-css"; document.head.appendChild(s);
  }
  function fila(f) {
    var c = nuevo("div", "fila");
    c.appendChild(nuevo("div", "orig", tx("Original: ", "Original: ") + f.os.join(" · ")));
    if (f.os.length > 1) c.appendChild(nuevo("div", "nota", tx("Varios originales se traducen igual: se corrigen todos.", "Several originals share this translation: all of them get fixed.")));
    var caja = nuevo("textarea"); caja.value = actual(f); c.appendChild(caja);
    var estado = nuevo("div", "estado"), avisado = null;
    var guardar = nuevo("button", "", tx("Guardar", "Save"));
    var volver = nuevo("button", "gris", tx("Volver a como estaba", "Restore"));
    function mostrar() { volver.style.display = propia(vivo, clave(f.a)) ? "" : "none"; }
    function hacer(t, listo) {
      try { escribir(f, t); } catch (e) {
        log(e); estado.textContent = tx("No pude guardar: ", "Could not save: ") + (e && e.message); return;
      }
      caja.value = actual(f); mostrar(); repintarJuego(f); estado.textContent = listo;
    }
    guardar.onclick = function () {
      var t = caja.value.replace(/\s*[\r\n]+\s*/g, " ").replace(/^\s+|\s+$/g, "");
      if (!t) { estado.textContent = tx("Escribe algo antes de guardar.", "Write something before saving."); return; }
      var no = faltan(actual(f), t);
      if (no.length && avisado !== t) {
        avisado = t;
        estado.textContent = tx("Falta " + no.join(" ") + ". Pulsa Guardar otra vez para guardar así.", "Missing " + no.join(" ") + ". Press Save again to save it like this.");
        return;
      }
      hacer(t, tx("Guardado.", "Saved."));
    };
    volver.onclick = function () { hacer(null, tx("Como estaba.", "Restored.")); };
    c.appendChild(guardar); c.appendChild(volver); c.appendChild(estado); mostrar();
    return c;
  }
  var EVENTOS = ["mousedown", "mouseup", "mousemove", "pointerdown", "pointerup", "touchstart", "touchmove", "touchend", "wheel", "click", "contextmenu"];
  function limpiarEntrada() {
    try { if (typeof Input !== "undefined" && Input.clear) Input.clear(); } catch (e) { log(e); }
    try { if (typeof TouchInput !== "undefined" && TouchInput.clear) TouchInput.clear(); } catch (e) { log(e); }
  }
  function abrir() {
    if (st.panel || !document.body) return;
    if (window.REX_MENU && window.REX_MENU.estado.abierto) return; // no dos paneles a la vez
    // El mapa (grande) se lee la primera vez que hace falta.
    var hay = st.mapa || cargarMapa();
    ponerCss();
    var p = nuevo("div"); p.id = "rexc";
    var caja = nuevo("div", "caja"), cab = nuevo("header"), cuerpo = nuevo("div", "cuerpo");
    cab.appendChild(nuevo("b", "", tx("REX · Corregir traducción", "REX · Fix translation")));
    cab.appendChild(nuevo("small", "", TECLA.n + " / Esc"));
    var x = nuevo("button", "gris", "✕"); x.onclick = cerrar; cab.appendChild(x);
    var filas = hay ? buscarFrases() : [];
    if (filas.length) {
      cuerpo.appendChild(nuevo("p", "nota", tx("Deja como están los códigos como \\C[2] o \\N[1].", "Keep codes such as \\C[2] or \\N[1] as they are.")));
      for (var i = 0; i < filas.length; i++) cuerpo.appendChild(fila(filas[i]));
    } else {
      cuerpo.appendChild(nuevo("p", "nota", hay ? tx("No veo ninguna frase de la traducción en pantalla.", "I can't see any translated line on screen.") : tx("Falta la lista de frases: pulsa «Aplicar al juego» en REX.", "The line list is missing: apply the translation again in REX.")));
    }
    caja.appendChild(cab); caja.appendChild(cuerpo); p.appendChild(caja);
    // Que el juego no reciba los clics ni los toques del panel.
    EVENTOS.forEach(function (ev) { p.addEventListener(ev, function (e) { e.stopPropagation(); }); });
    document.body.appendChild(p);
    st.panel = p; st.abierto = true; limpiarEntrada();
  }
  function cerrar() {
    if (st.panel && st.panel.parentNode) st.panel.parentNode.removeChild(st.panel);
    st.panel = null; st.abierto = false; limpiarEntrada();
  }
  function esTecla(e) { return e.keyCode === TECLA.c && !e.ctrlKey && !e.altKey && !e.shiftKey; }
  // En la ventana y en captura: el juego (y sus herramientas de prueba) no ven las teclas.
  // No se llama a preventDefault: escribir y moverse en el cuadro sigue funcionando.
  ["keydown", "keyup", "keypress"].forEach(function (ev) {
    window.addEventListener(ev, function (e) {
      var mia = esTecla(e);
      if (!st.abierto && !mia) return;
      e.stopImmediatePropagation();
      if (mia) e.preventDefault();
      if (ev !== "keydown" || e.repeat) return;
      try {
        if (mia) { if (st.abierto) cerrar(); else abrir(); }
        else if (e.keyCode === 27) cerrar();
      } catch (err) { log(err); cerrar(); }
    }, true);
  });
  window.REX_CORREGIR = { abrir: abrir, cerrar: cerrar, estado: st };
})();
