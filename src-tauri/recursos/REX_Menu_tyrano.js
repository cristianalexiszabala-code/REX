/* REX: menú de trucos para juegos TyranoScript / TyranoBuilder. Autor: CAZU.
 * Tecla Insert o F7. Lista con buscador de las variables del juego (f.*) y del sistema (sf.*):
 * subir, bajar, cambiar, fijar, deshacer y ver qué acaba de cambiar. Se quita desde REX y el juego queda como estaba.
 * ES5 a propósito: los NW.js viejos se cierran con sintaxis moderna. */
(function () {
  "use strict";
  var panel = null, filtro = "", grupo = "f";
  // Palabras para reconocer los valores por su nombre (las pone REX).
  var PAL = /*REX_PALABRAS*/[];
  // Lo elegido en REX › Ajustes: REX lo escribe aquí al instalar y al cambiarlo.
  var AJ = /*REX_AJUSTES*/{};
  var TECLA = AJ.tecla || { c: 45, n: "Insert" }, FAV_ARRIBA = AJ.favoritos !== false;
  function esTecla(e) {
    if (e.keyCode === 118 && !e.ctrlKey && !e.altKey && !e.shiftKey) return true; // F7 abre siempre
    return e.keyCode === TECLA.c && !!e.ctrlKey === !!TECLA.ctrl && !!e.altKey === !!TECLA.alt && !!e.shiftKey === !!TECLA.shift;
  }
  var CLAVE_FAV = "rex_favoritos_" + location.pathname, favoritos = [];
  try { favoritos = JSON.parse(localStorage.getItem(CLAVE_FAV) || "[]"); } catch (e) {}

  var cambios = 0, deshacer = [], fijos = [], foto = null, diff = [], reloj = null, lista = [], nota = "";

  function kag() { return window.TYRANO && window.TYRANO.kag; }
  function raiz(g) {
    var k = kag(); if (!k) return null;
    if (g === "sf") return k.variable && k.variable.sf;
    return k.stat && k.stat.f;
  }
  function enTitulo() {
    var k = kag();
    if (!k || !k.stat) return true;
    // Hay juegos que se juegan enteros en un guion llamado «title»: con valores puestos, ya hay partida.
    for (var n in k.stat.f) return false;
    return /title/i.test(String(k.stat.current_scenario || ""));
  }
  function esc(t) { return String(t).replace(/[&<>"]/g, function (c) { return { "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" }[c]; }); }

  /* ---------- reconocer por el nombre (misma tabla que REX) ---------- */
  var SEPARA = /[^A-Za-z0-9\u00C0-\u024F\u0370-\u04FF\u3040-\u9FFF\uAC00-\uD7AF]+/;
  function sinTilde(t) {
    return t.toLowerCase().replace(/[áàâãä]/g, "a").replace(/[éèêë]/g, "e").replace(/[íìîï]/g, "i")
      .replace(/[óòôõö]/g, "o").replace(/[úùûü]/g, "u").replace(/ñ/g, "n").replace(/ç/g, "c");
  }
  function palabras(n) {
    var t = String(n || "").replace(/([a-z0-9áéíóúñ])([A-ZÁÉÍÓÚÑ])/g, "$1 $2").split(SEPARA), r = [];
    for (var i = 0; i < t.length; i++) if (t[i]) r.push(sinTilde(t[i]));
    return r;
  }
  // {i: icono, o: orden, comun: no es un precio, color, tiempo…} o null.
  function categoria(nombre) {
    var p = palabras(nombre), junto = p.join(""), r = null, ruido = false, i, j;
    for (i = 0; i < PAL.length; i++) {
      var c = PAL[i];
      if (!c[0]) { for (j = 0; j < p.length; j++) if (c[3].indexOf(p[j]) >= 0) ruido = true; continue; }
      if (r) continue;
      for (j = 0; j < c[2].length; j++) if (junto.indexOf(c[2][j]) >= 0) r = { i: c[0], o: i };
      for (j = 0; !r && j < p.length; j++) if (c[3].indexOf(p[j]) >= 0) r = { i: c[0], o: i };
    }
    if (r) r.comun = !ruido;
    return r;
  }

  /* ---------- todos los valores, también los de dentro (3 niveles) ---------- */
  function todos(g) {
    var out = [], o = raiz(g), vistos = [];
    function mirar(ruta, nombre, v, nivel) {
      if (out.length >= 3000) return;
      if (v !== null && typeof v === "object") {
        if (nivel >= 3 || vistos.indexOf(v) >= 0) return;
        vistos.push(v);
        for (var k in v) if (Object.prototype.hasOwnProperty.call(v, k)) mirar(ruta.concat(k), nombre + " › " + k, v[k], nivel + 1);
        vistos.pop();
      } else if (typeof v === "number" || typeof v === "boolean" || typeof v === "string") out.push({ g: g, ruta: ruta, n: nombre, id: g + "." + nombre });
    }
    for (var k in o) if (Object.prototype.hasOwnProperty.call(o, k)) mirar([k], k, o[k], 0);
    return out;
  }
  function padre(o, ruta) {
    for (var i = 0; i < ruta.length - 1 && o && typeof o === "object"; i++) o = o[ruta[i]];
    return o && typeof o === "object" && Object.prototype.hasOwnProperty.call(o, ruta[ruta.length - 1]) ? o : null;
  }
  function leer(d) { var p = padre(raiz(d.g), d.ruta); return p ? p[d.ruta[d.ruta.length - 1]] : undefined; }
  function escribir(d, v) {
    var k = d.ruta[d.ruta.length - 1], p = padre(raiz(d.g), d.ruta), m = kag() && kag().menu;
    if (!p) return;
    p[k] = v;
    try {
      // Si el juego tiene ya una «foto» para guardar, también se cambia ahí.
      var s = d.g === "f" && m && m.snap && m.snap.stat && padre(m.snap.stat.f, d.ruta);
      if (s) s[k] = v;
      if (d.g === "sf" && kag().saveSystemVariable) kag().saveSystemVariable();
    } catch (e) { console.warn("[REX]", e); }
  }
  // Muchos juegos guardan los números como texto ("10"): se les suma, pero siguen siendo texto.
  function esNumero(v) { return typeof v === "number" || (typeof v === "string" && /^-?\d+(\.\d+)?$/.test(v)); }
  function ver(v) { return v === true ? "sí" : v === false ? "no" : String(v); }
  function adaptar(antes, v) {
    if (antes === undefined || (antes !== null && typeof antes === "object")) return undefined;
    if (typeof antes === "string") return String(v);
    if (typeof antes === "boolean") return !!v;
    var n = Number(v);
    return String(v) !== "" && isFinite(n) ? n : undefined;
  }
  function fijoDe(id) { for (var i = 0; i < fijos.length; i++) if (fijos[i].d.id === id) return fijos[i]; return null; }
  function cambiar(d, valor) {
    var antes = leer(d), v = adaptar(antes, valor);
    nota = "";
    if (v === undefined) { nota = "Escribe un número"; return; }
    if (v === antes) return;
    escribir(d, v);
    var quedo = leer(d), f = fijoDe(d.id);
    if (quedo !== v) nota = "El juego no lo aceptó: quedó en " + ver(quedo);
    if (f) f.v = quedo;
    deshacer.push([d, antes]); if (deshacer.length > 20) deshacer.shift();
    if (d.g === "f") cambios++;
  }
  function volver() {
    var u = deshacer.pop(); if (!u) return;
    escribir(u[0], u[1]);
    var f = fijoDe(u[0].id); if (f) f.v = u[1];
    if (u[0].g === "f" && cambios) cambios--;
  }
  function olvidar() { cambios = 0; deshacer = []; fijos = []; foto = null; diff = []; parar(); }
  function parar() { if (reloj && !fijos.length) { clearInterval(reloj); reloj = null; } }
  function fijar(d) {
    var f = fijoDe(d.id);
    if (f) fijos.splice(fijos.indexOf(f), 1);
    else fijos.push({ d: d, v: leer(d) });
    if (fijos.length && !reloj) reloj = setInterval(function () {
      if (enTitulo()) return olvidar();
      for (var i = 0; i < fijos.length; i++) if (leer(fijos[i].d) !== fijos[i].v) escribir(fijos[i].d, fijos[i].v);
    }, 300);
    parar();
  }
  function retratar() {
    var f = {}, l = todos("f");
    for (var i = 0; i < l.length; i++) f[l[i].id] = leer(l[i]);
    return f;
  }
  function guardado() { if (cambios) nota = "Partida guardada con tus cambios"; cambios = 0; pintar(); }
  // Saber cuándo se guarda o se carga otra partida.
  function enganchar() {
    var m = kag() && kag().menu;
    if (!m || m.rexPuesto) return;
    m.rexPuesto = true;
    var guardar = m.doSave, cargar = m.loadGameData;
    if (typeof guardar === "function") m.doSave = function (num, cb) {
      return guardar.call(this, num, function () { guardado(); if (cb) return cb.apply(this, arguments); });
    };
    if (typeof cargar === "function") m.loadGameData = function () { olvidar(); return cargar.apply(this, arguments); };
  }

  /* ---------- la otra mitad del menú: la ventana de REX con las partidas guardadas ----------
   * Se le avisa con un archivo en la carpeta temporal; REX lo borra cuando lo atiende. */
  var MIA = (function () {
    if (typeof require !== "function") return null;
    try {
      var path = require("path"), fs = require("fs"), sitios = [];
      if (process.mainModule && process.mainModule.filename) sitios.push(path.dirname(process.mainModule.filename));
      sitios.push(path.dirname(decodeURIComponent(location.pathname).replace(/^\/([A-Za-z]:)/, "$1")), process.cwd());
      for (var i = 0; i < sitios.length; i++) {
        var d = path.join(sitios[i], "data", "others");
        if (fs.existsSync(path.join(d, "REX_Menu_tyrano.js"))) return d;
      }
    } catch (e) { console.warn("[REX]", e); }
    return null;
  })();
  function avisarREX(nombre) {
    var f = require("path").join(require("os").tmpdir(), nombre);
    require("fs").writeFileSync(f, JSON.stringify({ dir: MIA, t: Date.now() / 1000 }));
    return f;
  }
  function abrirPartidas() {
    var fs, f;
    try { fs = require("fs"); f = avisarREX("rex_menu_abrir.json"); } catch (e) { nota = "No pude llamar a REX. Ábrelo y entra en Trucos."; return pintar(); }
    nota = "Abriendo tus partidas guardadas…"; pintar();
    var veces = 0, espera = setInterval(function () {
      if (!fs.existsSync(f)) { clearInterval(espera); nota = ""; if (panel) alternar(); return; }
      if (++veces < 12) return;
      clearInterval(espera);
      try { fs.unlinkSync(f); } catch (e) { console.warn("[REX]", e); }
      nota = "REX no está abierto. Ábrelo y vuelve a pulsar aquí."; pintar();
    }, 250);
  }
  if (MIA) try { avisarREX("rex_menu_vivo.json"); } catch (e) { console.warn("[REX]", e); }

  /* ---------- panel ---------- */
  function css(el, o) { for (var k in o) el.style[k] = o[k]; }
  // Sin `gap`, `inset` ni `min()`: hay juegos con Chromium 41.
  var CSS = (function () {
    var p = "#rexMenuTyrano";
    return [
      p + "{display:-webkit-flex;display:flex;-webkit-flex-direction:column;flex-direction:column;overflow:hidden;color:#ececea;font:15px/1.35 'Segoe UI',Roboto,Arial,sans-serif;border-radius:6px;text-align:left}",
      p + " *{box-sizing:border-box} " + p + " button," + p + " input{width:auto;margin:0;display:inline-block;font:inherit;text-transform:none;letter-spacing:normal;text-shadow:none;box-shadow:none;vertical-align:middle}",
      p + " button{background:none;border:1px solid #46494e;color:#ececea;border-radius:6px;padding:4px 7px;min-height:32px;cursor:pointer} " + p + " button:hover{background:#26282b}",
      p + " button.p," + p + " button.si{background:#ececea;border-color:#ececea;color:#17181a;font-weight:600}",
      p + " button:focus," + p + " input:focus{outline:2px solid #ececea;outline-offset:1px}",
      p + " input{background:#0f1011;border:1px solid #46494e;color:#ececea;border-radius:6px;padding:4px 7px;min-height:32px}",
      p + " .cab," + p + " .pie," + p + " .fila{display:-webkit-flex;display:flex;-webkit-align-items:center;align-items:center}",
      p + " .cab," + p + " .pie," + p + " .tabs{-webkit-flex-shrink:0;flex-shrink:0}",
      p + " .cab{min-height:52px;padding:6px 14px;border-bottom:1px solid #2c2e31} " + p + " .cab b{-webkit-flex:1;flex:1;font-size:17px;font-weight:600}",
      p + " small{color:#9a9ca0;font-size:13px} " + p + " .cab>*," + p + " .pie>*{margin-left:8px} " + p + " .cab>b," + p + " .pie>small{margin-left:0}",
      p + " .tabs{padding:0 14px;border-bottom:1px solid #2c2e31} " + p + " .tabs button{border:0;border-bottom:2px solid transparent;border-radius:0;background:none;color:#9a9ca0;padding:9px 0;margin-right:22px} " + p + " .tabs button.on{color:#ececea;border-bottom-color:#ececea}",
      p + " .cuerpo{overflow:auto;-webkit-flex:1;flex:1;min-height:0;padding-bottom:8px}",
      p + " .fila{min-height:48px;padding:6px 14px} " + p + " .fila>*{margin-left:5px;-webkit-flex-shrink:0;flex-shrink:0}",
      p + " .fila>span{margin-left:0;-webkit-flex:1;flex:1;-webkit-flex-shrink:1;flex-shrink:1;min-width:0;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}",
      p + " .sw{position:relative;width:38px;height:22px;min-height:0;padding:0;border:0;border-radius:11px;background:#45484d} " + p + " .sw.si{background:#f0b429} " + p + " .sw:hover{background:#45484d} " + p + " .sw.si:hover{background:#f0b429}",
      p + " .sw:after{content:'';position:absolute;left:2px;top:2px;width:18px;height:18px;border-radius:9px;background:#d9d9d7} " + p + " .sw.si:after{left:18px;background:#17181a}",
      p + " .estrella{border-color:transparent;color:#9a9ca0;padding:4px 5px} " + p + " .estrella.si{background:none;border-color:transparent;color:#f0b429;font-weight:400} " + p + " .estrella.si:hover{background:#26282b}",
      p + " .titulo{color:#9a9ca0;font-size:13px;padding:14px 14px 4px}",
      p + " .linea{padding:6px 14px;color:#9a9ca0;font-size:13px} " + p + " .fallo{color:#ef7a6d}",
      p + " .cuerpo>input{display:block;width:calc(100% - 28px);margin:10px 14px 0}",
      p + " .opcion{display:block;width:100%;border:0;border-radius:0;text-align:left;padding:10px 14px;min-height:48px;white-space:normal} " + p + " .opcion small{display:block}",
      p + " .pie{min-height:52px;padding:8px 14px;border-top:1px solid #2c2e31} " + p + " .pie>small{-webkit-flex:1;flex:1}"
    ].join("\n");
  })();
  function ponerCss() {
    if (document.getElementById("rexmt-css")) return;
    var s = document.createElement("style"); s.id = "rexmt-css"; s.textContent = CSS;
    (document.head || document.body).appendChild(s);
  }
  // El juego no debe recibir nada de lo que se haga sobre el panel.
  var EVENTOS = ["keydown", "keyup", "keypress", "mousedown", "mouseup", "mousemove", "click", "dblclick", "contextmenu", "touchstart", "touchmove", "touchend", "wheel", "mousewheel", "pointerdown", "pointerup", "pointermove"];
  function parar_evento(e) {
    if ((e.type === "keydown" || e.type === "keyup") && esTecla(e)) return;
    e.stopPropagation();
  }
  function crear() {
    ponerCss();
    panel = document.createElement("div");
    panel.id = "rexMenuTyrano";
    var lado = AJ.posicion === "izq" ? { left: "2%" } : AJ.posicion === "centro" ? { left: "50%", marginLeft: "-240px" } : { right: "2%" };
    css(panel, lado);
    css(panel, { position: "fixed", top: "3%", zoom: (AJ.tamano || 100) / 100, width: "480px", maxWidth: "96%", maxHeight: "94%", zIndex: 2147483647,
      background: "rgba(23,24,26," + (AJ.opacidad || 100) / 100 + ")" });
    for (var i = 0; i < EVENTOS.length; i++) panel.addEventListener(EVENTOS[i], parar_evento, false);
    document.body.appendChild(panel);
    enganchar();
    diff = [];
    if (foto && !enTitulo()) {
      var l = todos("f");
      for (var j = 0; j < l.length && diff.length < 60; j++) if (foto.hasOwnProperty(l[j].id) && foto[l[j].id] !== leer(l[j])) diff.push([l[j], foto[l[j].id], leer(l[j])]);
    }
    nota = ""; eligiendo = true;
    pintar();
  }
  function boton(dato, texto, titulo) { return "<button " + dato + (titulo ? ' title="' + titulo + '"' : "") + ">" + texto + "</button>"; }
  function hielo(i, d) { var f = !!fijoDe(d.id); return boton('data-h="' + i + '"' + (f ? ' class="si"' : ""), f ? "Fijo" : "Fijar", "Fijar: el juego no lo puede cambiar"); }
  function nombreHtml(d) { return '<span title="' + esc(d.n) + '">' + esc(d.n) + "</span>"; }
  var RENGLON = '<div class="fila">';
  function meter(d) { lista.push(d); return lista.length - 1; }
  function fila(d) {
    var v = leer(d), i = meter(d), h = RENGLON + nombreHtml(d);
    if (typeof v === "boolean") h += boton('class="sw' + (v ? " si" : "") + '" data-n="' + i + '" data-b="1" aria-label="' + ver(v) + '"', "");
    else {
      if (esNumero(v)) h += boton('data-n="' + i + '" data-d="-10"', "-10") + boton('data-n="' + i + '" data-d="-1"', "-1");
      h += '<input data-n="' + i + '" value="' + esc(v) + '" style="width:' + (esNumero(v) ? 64 : 140) + 'px">';
      if (esNumero(v)) h += boton('data-n="' + i + '" data-d="1"', "+1") + boton('data-n="' + i + '" data-d="10"', "+10");
    }
    var fav = favoritos.indexOf(d.id) >= 0;
    return h + hielo(i, d) + boton('data-f="' + i + '" class="estrella' + (fav ? " si" : "") + '"', fav ? "★" : "☆", "Favorito") + "</div>";
  }
  // Lo primero al abrir: con cuál de los dos menús trabajar.
  var eligiendo = false;
  function cabeza(extra) { return '<div class="cab"><b>Trucos</b><small>' + esc(TECLA.n) + " o F7 para cerrar</small>" + (extra || "") + "</div>"; }
  function elegir() {
    function opcion(a, t, texto) { return boton('class="opcion" data-a="' + a + '"', t + "<small>" + texto + "</small>"); }
    return cabeza() + '<div class="cuerpo">' + titulo("¿Qué quieres hacer?") +
      opcion("vivo", "Cambiar ahora", "Tecla 1. Lo ves al momento. Después guarda la partida.") +
      opcion("partidas", "Cambiar mi partida guardada", "Tecla 2. Se abre en la ventana de REX, con copia por si acaso." + (MIA ? "" : " En este juego ábrela desde REX: ficha del juego, Trucos.")) +
      (nota ? '<div class="linea fallo">' + esc(nota) + "</div>" : "") + "</div>";
  }
  function escoger(vivo) {
    if (vivo) { eligiendo = false; nota = ""; return pintar(); }
    if (MIA) return abrirPartidas();
    nota = "Este juego no puede llamar a REX. Abre la ventana de trucos desde la ficha del juego."; pintar();
  }
  function titulo(t) { return '<div class="titulo">' + t + "</div>"; }
  function pintar() {
    if (!panel) return;
    lista = [];
    if (eligiendo) {
      panel.innerHTML = elegir();
      var cartas = panel.getElementsByTagName("button");
      for (var q = 0; q < cartas.length; q++) cartas[q].onclick = pulsar;
      return;
    }
    var antes = panel.querySelector(".cuerpo"), tope = antes ? antes.scrollTop : 0, k = kag(), i;
    var h = cabeza(boton('data-a="menus"', "Cambiar de menú")) + '<div class="tabs">' +
      boton('data-g="f"' + (grupo === "f" ? ' class="on"' : ""), "Partida") +
      boton('data-g="sf"' + (grupo === "sf" ? ' class="on"' : ""), "Sistema") + '</div><div class="cuerpo">' +
      '<input id="rexFiltro" placeholder="Buscar nombre o número" value="' + esc(filtro) + '">';
    if (nota) h += '<div class="linea fallo">' + esc(nota) + "</div>";
    if (!raiz(grupo) || (grupo === "f" && enTitulo())) h += '<div class="linea">Empieza o carga una partida para usar los trucos.</div>';
    else {
      var l = todos(grupo), f = filtro.toLowerCase(), numero = /^-?\d+(\.\d+)?$/.test(f) ? +f : null, ver_ = [];
      for (i = 0; i < l.length; i++) {
        var v = leer(l[i]);
        if (l[i].n.toLowerCase().indexOf(f) >= 0 || (numero !== null && esNumero(v) && +v === numero)) ver_.push(l[i]);
      }
      if (!filtro && grupo === "f") {
        if (fijos.length) {
          h += titulo("Fijados");
          for (i = 0; i < fijos.length; i++) h += RENGLON + nombreHtml(fijos[i].d) + "<small>" + esc(ver(fijos[i].v)) + "</small>" + boton('data-h="' + meter(fijos[i].d) + '"', "Soltar") + "</div>";
          if (fijos.length > 1) h += RENGLON + "<span></span>" + boton('data-a="soltar"', "Soltar todos") + "</div>";
        }
        if (diff.length) {
          h += titulo("Lo que acaba de cambiar");
          for (i = 0; i < diff.length; i++) h += RENGLON + nombreHtml(diff[i][0]) + "<small>" + esc(ver(diff[i][1])) + " → <b>" + esc(ver(diff[i][2])) + "</b></small>" + hielo(meter(diff[i][0]), diff[i][0]) + "</div>";
        } else h += '<div class="linea">Cierra el menú, haz algo en el juego y vuelve a abrirlo: aquí sale qué cambió.</div>';
        var comun = [];
        for (i = 0; i < l.length; i++) { var c = categoria(l[i].n); if (c && c.comun && esNumero(leer(l[i]))) comun.push([c.o, i]); }
        comun.sort(function (a, b) { return a[0] - b[0] || a[1] - b[1]; });
        if (comun.length) {
          h += titulo("Lo más usado");
          for (i = 0; i < comun.length && i < 30; i++) h += fila(l[comun[i][1]]);
        }
        h += titulo("Todos los valores");
      }
      ver_.sort(function (a, b) { return (FAV_ARRIBA ? (favoritos.indexOf(b.id) >= 0) - (favoritos.indexOf(a.id) >= 0) : 0) || (a.n < b.n ? -1 : a.n > b.n ? 1 : 0); });
      for (i = 0; i < ver_.length && i < 300; i++) h += fila(ver_[i]);
      if (!ver_.length) h += '<div class="linea">No hay variables' + (filtro ? " con eso" : " todavía") + ".</div>";
    }
    // Pie fijo: cambios sin guardar, deshacer y guardar.
    var pie = (deshacer.length ? boton('data-a="deshacer"', "Deshacer") : "") +
      (k && k.menu && k.menu.displaySave ? boton('data-a="guardar" class="p"', "Guardar partida") : "");
    h += "</div>";
    if (pie || cambios) h += '<div class="pie"><small>' + (cambios ? cambios + (cambios === 1 ? " cambio" : " cambios") + " sin guardar" : "") + "</small>" + pie + "</div>";
    panel.innerHTML = h;
    panel.querySelector(".cuerpo").scrollTop = tope;
    var caja = document.getElementById("rexFiltro");
    caja.oninput = function () { filtro = caja.value; pintar(); var g = document.getElementById("rexFiltro"); g.focus(); g.selectionStart = g.selectionEnd = g.value.length; };
    var bs = panel.getElementsByTagName("button"), ins = panel.getElementsByTagName("input");
    for (var b = 0; b < bs.length; b++) bs[b].onclick = pulsar;
    for (var j = 0; j < ins.length; j++) if (ins[j].id !== "rexFiltro") ins[j].onchange = cambio;
  }
  function pulsar() {
    var g = this.getAttribute("data-g"), a = this.getAttribute("data-a");
    if (g) { grupo = g; nota = ""; return pintar(); }
    if (a === "deshacer") { volver(); return pintar(); }
    if (a === "soltar") { fijos = []; parar(); return pintar(); }
    if (a === "menus") { eligiendo = true; return pintar(); }
    if (a === "vivo" || a === "partidas") return escoger(a === "vivo");
    if (a === "guardar") { alternar(); kag().menu.displaySave(); return; }
    var fa = this.getAttribute("data-f");
    if (fa !== null) {
      var id = lista[+fa].id, p = favoritos.indexOf(id);
      if (p >= 0) favoritos.splice(p, 1); else favoritos.push(id);
      try { localStorage.setItem(CLAVE_FAV, JSON.stringify(favoritos)); } catch (e) {}
      return pintar();
    }
    var h = this.getAttribute("data-h");
    if (h !== null) { fijar(lista[+h]); return pintar(); }
    var d = lista[+this.getAttribute("data-n")];
    if (!d) return;
    if (this.getAttribute("data-b")) cambiar(d, !leer(d));
    else cambiar(d, (+leer(d) || 0) + (+this.getAttribute("data-d")));
    pintar();
  }
  function cambio() {
    var d = lista[+this.getAttribute("data-n")];
    if (!d) return;
    cambiar(d, this.value);
    // Sin repintar enseguida: el clic que sacó el cursor de la caja se perdería.
    setTimeout(pintar, 200);
  }
  function alternar() {
    if (panel) {
      if (!enTitulo()) foto = retratar();
      panel.parentNode.removeChild(panel); panel = null;
    } else crear();
  }
  window.addEventListener("keydown", function (e) {
    if (esTecla(e) && !e.repeat) { e.preventDefault(); e.stopPropagation(); alternar(); }
    else if (panel && eligiendo && (e.keyCode === 49 || e.keyCode === 50 || e.keyCode === 97 || e.keyCode === 98)) { e.preventDefault(); e.stopPropagation(); escoger(e.keyCode % 48 === 1); }
  }, true);
  window.REX_MENU = { alternar: alternar };
})();
