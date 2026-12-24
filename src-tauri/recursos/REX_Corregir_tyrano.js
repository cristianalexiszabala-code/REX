/* REX_Corregir_tyrano.js — corregir la traducción mientras juegas (F8). Lo pone y lo quita REX. · CAZU
   ES5 a propósito (ver REX_Menu.js). Sin require('fs') no se activa. */
(function () {
  "use strict";
  if (typeof window === "undefined" || window.REX_CORREGIR || typeof require !== "function") return;

  var AJ = /*REX_AJUSTES*/{};
  var TECLA = AJ.tecla || { c: 119, n: "F8" };
  var HECHAS = "REX_correcciones.json", MAPA = "REX_Corregir_textos.json";
  var ETIQUETA = /(\[(?:[^\]"']|"[^"]*"|'[^']*')*\])/;
  var fs, path, carpeta = null;

  function log(e) { try { console.warn("[REX]", e); } catch (_) { /* nada */ } }

  try {
    fs = require("fs"); path = require("path");
    var bases = [decodeURIComponent(location.pathname).replace(/^\/([A-Za-z]:)/, "$1")];
    if (typeof process !== "undefined" && process.mainModule) bases.push(process.mainModule.filename);
    for (var b = 0; b < bases.length && !carpeta; b++) {
      var d = path.join(path.dirname(bases[b]), "data", "others");
      if (fs.existsSync(path.join(d, "REX_Corregir_tyrano.js"))) carpeta = d;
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
  function clave(s) { return String(s).replace(/\s+/g, ""); }
  function propia(o, k) { return Object.prototype.hasOwnProperty.call(o, k); }
  // Una línea del guion: [texto, etiqueta, texto, …]; los textos están en las posiciones pares.
  function partir(linea) { return String(linea).split(new RegExp(ETIQUETA.source)); }
  function trozos(linea) {
    var p = partir(linea), v = [];
    for (var i = 0; i < p.length; i += 2) if (clave(p[i])) v.push(p[i]);
    return v;
  }
  function recortar(s) { return String(s).replace(/^\s+|\s+$/g, ""); }

  /* ---------- lo ya corregido ---------- */
  var vivo = {}, lineas = {};
  function cargarVivo(datos) {
    vivo = {}; lineas = {};
    var lista = datos && datos.lista;
    for (var i = 0; lista && i < lista.length; i++) {
      var c = lista[i];
      if (!c || typeof c.a !== "string" || typeof c.t !== "string" || c.t === c.a) continue;
      lineas[clave(c.a)] = c.t;
      var a = trozos(c.a), t = trozos(c.t);
      for (var j = 0; j < a.length && j < t.length; j++) if (a[j] !== t[j]) vivo[clave(a[j])] = recortar(t[j]);
    }
  }
  cargarVivo(leerJson(HECHAS));

  /* ---------- qué hay en pantalla ---------- */
  var st = { abierto: false, panel: null, dichos: [], mapa: null, origen: "", destino: "" };
  function anotar(t) {
    if (typeof t !== "string" || !clave(t)) return;
    var v = st.dichos, p = v.indexOf(t);
    if (p >= 0) v.splice(p, 1);
    v.push(t);
    if (v.length > 12) v.shift();
  }
  // Se cambia una copia de los parámetros: el guion en memoria queda como estaba.
  function enganchar(etiqueta, campo) {
    try {
      var tag = tyrano.plugin.kag.tag[etiqueta], original = tag.start;
      tag.start = function (pm) {
        try {
          var t = pm && pm[campo];
          if (typeof t === "string" && !this.kag.stat.is_script && !this.kag.stat.is_html) {
            anotar(t);
            var k = clave(t);
            if (propia(vivo, k)) {
              var copia = {};
              for (var n in pm) copia[n] = pm[n];
              copia[campo] = vivo[k];
              return original.call(this, copia);
            }
          }
        } catch (e) { log(e); }
        return original.apply(this, arguments);
      };
    } catch (e) { log(e); }
  }
  enganchar("text", "val"); enganchar("glink", "text"); enganchar("ptext", "text"); enganchar("button", "text");

  function cargarMapa() {
    var datos = leerJson(MAPA);
    if (!datos || !datos.pares) return false;
    var m = {}, todas = {};
    for (var i = 0; i < datos.pares.length; i++) {
      var o = datos.pares[i][0], a = datos.pares[i][1] || o, k = clave(a);
      if (!propia(todas, k)) {
        todas[k] = { a: a, os: [] };
        var t = trozos(a);
        for (var j = 0; j < t.length; j++) (m[clave(t[j])] || (m[clave(t[j])] = [])).push(todas[k]);
      }
      todas[k].os.push(o);
    }
    st.mapa = m; st.origen = datos.origen; st.destino = datos.destino;
    return true;
  }
  function buscarFrases() {
    var v = [];
    for (var i = st.dichos.length - 1; i >= 0; i--) {
      var k = clave(st.dichos[i]), f = propia(st.mapa, k) ? st.mapa[k] : [];
      for (var j = 0; j < f.length && v.length < 40; j++) if (v.indexOf(f[j]) < 0) v.push(f[j]);
    }
    return v;
  }

  /* ---------- guardar ---------- */
  // t = null: volver a como estaba. Se anota (t = a) por si REX ya había guardado la corrección en su memoria.
  function escribir(f, t) {
    var destino = path.join(carpeta, HECHAS), previo = leerJson(HECHAS);
    if (!previo && fs.existsSync(destino)) fs.writeFileSync(destino + ".bak", fs.readFileSync(destino));
    var lista = (previo && previo.lista) || [], v = [];
    for (var i = 0; i < lista.length; i++) if (f.os.indexOf(lista[i].o) < 0 && clave(lista[i].a) !== clave(f.a)) v.push(lista[i]);
    for (var j = 0; j < f.os.length; j++) v.push({ o: f.os[j], a: f.a, t: t === null ? f.a : t });
    var datos = { origen: st.origen, destino: st.destino, lista: v };
    fs.writeFileSync(destino + ".tmp", JSON.stringify(datos, null, 1));
    fs.renameSync(destino + ".tmp", destino);
    cargarVivo(datos);
  }

  /* ---------- panel ---------- */
  function tx(es, en) { return st.destino === "es" || st.destino === "pt" ? es : en; }
  function actual(f) { var k = clave(f.a); return propia(lineas, k) ? lineas[k] : f.a; }
  function nuevo(tipo, clase, texto) {
    var n = document.createElement(tipo);
    if (clase) n.className = clase;
    if (texto !== undefined) n.textContent = texto;
    return n;
  }
  var CSS = "#rexc{position:fixed;left:0;top:0;right:0;bottom:0;z-index:2147483000;background:rgba(5,4,14,.66);display:flex;align-items:center;justify-content:center;font:15px/1.4 Segoe UI,Arial,sans-serif;color:#eee;text-align:left}" +
    "#rexc .caja{width:92%;max-width:640px;max-height:90%;display:flex;flex-direction:column;background:#17132e;border:1px solid #5b4bc4;border-radius:14px}" +
    "#rexc header{display:flex;align-items:center;padding:10px 14px;border-bottom:1px solid #322a63}#rexc header b{flex:1}#rexc header small{color:#a9a0d8;margin-right:10px}" +
    "#rexc .cuerpo{overflow:auto;padding:10px 14px}#rexc .fila{background:#201a40;border-radius:10px;padding:10px;margin-bottom:10px}" +
    "#rexc .orig{color:#a9a0d8;white-space:pre-wrap;word-break:break-word;user-select:text}" +
    "#rexc textarea{width:100%;box-sizing:border-box;min-height:44px;margin:6px 0 0;background:#0f0c22;color:#fff;border:1px solid #4a3fa0;border-radius:8px;padding:7px;font:inherit;user-select:text;-webkit-user-select:text}" +
    "#rexc button{background:#5b4bc4;color:#fff;border:0;border-radius:8px;padding:7px 14px;margin:8px 8px 0 0;font:inherit;cursor:pointer}#rexc button.gris{background:#342c66}#rexc .estado{color:#ffd479}";
  function fila(f) {
    var c = nuevo("div", "fila"), cajas = [];
    var orig = f.os.map(function (o) { return trozos(o).join(" "); }).join(" · ");
    c.appendChild(nuevo("div", "orig", "Original: " + orig));
    function rellenar() {
      var t = trozos(actual(f));
      for (var i = 0; i < cajas.length; i++) cajas[i].value = recortar(t[i] || "");
    }
    for (var i = 0; i < trozos(f.a).length; i++) { var caja = nuevo("textarea"); cajas.push(caja); c.appendChild(caja); }
    var estado = nuevo("div", "estado");
    var guardar = nuevo("button", "", tx("Guardar", "Save"));
    var volver = nuevo("button", "gris", tx("Volver a como estaba", "Restore"));
    function mostrar() { rellenar(); volver.style.display = propia(lineas, clave(f.a)) ? "" : "none"; }
    function hacer(t, listo) {
      var antes = trozos(actual(f));
      try { escribir(f, t); } catch (e) { log(e); estado.textContent = tx("No pude guardar: ", "Could not save: ") + (e && e.message); return; }
      // Las opciones que están en pantalla cambian ya; el diálogo, la próxima vez que salga.
      var ahora = trozos(actual(f));
      Array.prototype.forEach.call(document.querySelectorAll(".glink_button"), function (g) {
        for (var i = 0; i < antes.length; i++) if (clave(g.textContent) === clave(antes[i]) && ahora[i]) g.textContent = recortar(ahora[i]);
      });
      mostrar(); estado.textContent = listo;
    }
    guardar.onclick = function () {
      var p = partir(f.a), n = 0;
      for (var i = 0; i < p.length; i += 2) {
        if (!clave(p[i])) continue;
        var v = recortar(cajas[n++].value.replace(/[\r\n]+/g, " "));
        if (!v) { estado.textContent = tx("Escribe algo antes de guardar.", "Write something before saving."); return; }
        if (/[\[\]]/.test(v)) { estado.textContent = tx("No uses corchetes [ ].", "Don't use square brackets [ ]."); return; }
        // Se conservan los espacios que había junto a las etiquetas.
        p[i] = p[i].match(/^\s*/)[0] + v + p[i].match(/\s*$/)[0];
      }
      hacer(p.join(""), tx("Guardado. Se verá la próxima vez que salga.", "Saved. You'll see it next time."));
    };
    volver.onclick = function () { hacer(null, tx("Como estaba.", "Restored.")); };
    c.appendChild(guardar); c.appendChild(volver); c.appendChild(estado); mostrar();
    return c;
  }
  function abrir() {
    if (st.panel || !document.body || document.getElementById("rexMenuTyrano")) return;
    var hay = st.mapa || cargarMapa();
    var p = nuevo("div"); p.id = "rexc";
    var css = nuevo("style", "", CSS), caja = nuevo("div", "caja"), cab = nuevo("header"), cuerpo = nuevo("div", "cuerpo");
    cab.appendChild(nuevo("b", "", tx("REX · Corregir traducción", "REX · Fix translation")));
    cab.appendChild(nuevo("small", "", TECLA.n + " / Esc"));
    var x = nuevo("button", "gris", "✕"); x.onclick = cerrar; cab.appendChild(x);
    var filas = hay ? buscarFrases() : [];
    for (var i = 0; i < filas.length; i++) cuerpo.appendChild(fila(filas[i]));
    if (!filas.length) cuerpo.appendChild(nuevo("p", "", tx("No veo ninguna frase de la traducción en pantalla.", "I can't see any translated line on screen.")));
    caja.appendChild(cab); caja.appendChild(cuerpo); p.appendChild(css); p.appendChild(caja);
    ["mousedown", "mouseup", "mousemove", "pointerdown", "pointerup", "touchstart", "touchmove", "touchend", "wheel", "mousewheel", "click", "contextmenu"].forEach(function (ev) {
      p.addEventListener(ev, function (e) { e.stopPropagation(); });
    });
    document.body.appendChild(p);
    st.panel = p; st.abierto = true;
  }
  function cerrar() {
    if (st.panel && st.panel.parentNode) st.panel.parentNode.removeChild(st.panel);
    st.panel = null; st.abierto = false;
  }
  // En la ventana y en captura: el juego no ve las teclas; escribir en el cuadro sigue funcionando.
  ["keydown", "keyup", "keypress"].forEach(function (ev) {
    window.addEventListener(ev, function (e) {
      var mia = e.keyCode === TECLA.c && !e.ctrlKey && !e.altKey && !e.shiftKey;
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
