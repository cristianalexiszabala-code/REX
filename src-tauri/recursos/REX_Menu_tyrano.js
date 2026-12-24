/* REX: menú de trucos para juegos TyranoScript / TyranoBuilder. Autor: CAZU.
 * Tecla Insert o F7. Lista con buscador de las variables del juego (f.*) y del sistema (sf.*):
 * subir, bajar, cambiar o activar/desactivar. Se quita desde REX y el juego queda como estaba.
 * ES5 a propósito: los NW.js viejos se cierran con sintaxis moderna. */
(function () {
  "use strict";
  var panel = null, filtro = "", grupo = "f";
  // Lo elegido en REX › Ajustes: REX lo escribe aquí al instalar y al cambiarlo.
  var AJ = /*REX_AJUSTES*/{};
  var TECLA = AJ.tecla || { c: 45, n: "Insert" }, FAV_ARRIBA = AJ.favoritos !== false;
  function esTecla(e) {
    if (e.keyCode === 118 && !e.ctrlKey && !e.altKey && !e.shiftKey) return true; // F7 abre siempre
    return e.keyCode === TECLA.c && !!e.ctrlKey === !!TECLA.ctrl && !!e.altKey === !!TECLA.alt && !!e.shiftKey === !!TECLA.shift;
  }
  var CLAVE_FAV = "rex_favoritos_" + location.pathname, favoritos = [];
  try { favoritos = JSON.parse(localStorage.getItem(CLAVE_FAV) || "[]"); } catch (e) {}
  function esFav(n) { return favoritos.indexOf(grupo + "." + n) >= 0; }

  function kag() { return window.TYRANO && window.TYRANO.kag; }
  function vars() {
    var k = kag(); if (!k) return null;
    if (grupo === "sf") return k.variable && k.variable.sf;
    return k.stat && k.stat.f;
  }
  function guardar() {
    var k = kag();
    try { if (grupo === "sf" && k && k.saveSystemVariable) k.saveSystemVariable(); } catch (e) {}
  }
  function esc(t) { return String(t).replace(/[&<>"]/g, function (c) { return { "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" }[c]; }); }

  function css(el, o) { for (var k in o) el.style[k] = o[k]; }
  function crear() {
    panel = document.createElement("div");
    panel.id = "rexMenuTyrano";
    var lado = AJ.posicion === "izq" ? { left: "2%" } : AJ.posicion === "centro" ? { left: "50%", marginLeft: "-190px" } : { right: "2%" };
    css(panel, lado);
    css(panel, { position: "fixed", top: "4%", zoom: (AJ.tamano || 100) / 100, width: "380px", maxHeight: "90%", overflow: "auto", zIndex: 2147483647,
      background: "rgba(14,16,28," + (AJ.opacidad || 96) / 100 + ")", color: "#eee", font: "14px sans-serif", borderRadius: "10px", padding: "10px", boxShadow: "0 6px 30px #000" });
    panel.addEventListener("keydown", function (e) { e.stopPropagation(); }, false);
    panel.addEventListener("mousedown", function (e) { e.stopPropagation(); }, false);
    panel.addEventListener("click", function (e) { e.stopPropagation(); }, false);
    document.body.appendChild(panel);
    pintar();
  }
  function fila(nombre, v) {
    var n = esc(nombre), h = '<div style="display:flex;gap:4px;align-items:center;margin:3px 0"><span style="flex:1;overflow:hidden;text-overflow:ellipsis" title="' + n + '">' + n + "</span>";
    if (typeof v === "number") {
      h += '<button data-n="' + n + '" data-d="-10">-10</button><button data-n="' + n + '" data-d="-1">-1</button>' +
        '<input data-n="' + n + '" value="' + v + '" style="width:70px">' +
        '<button data-n="' + n + '" data-d="1">+1</button><button data-n="' + n + '" data-d="10">+10</button>';
    } else if (typeof v === "boolean") {
      h += '<button data-n="' + n + '" data-b="1">' + (v ? "✔ sí" : "✘ no") + "</button>";
    } else if (typeof v === "string") {
      h += '<input data-n="' + n + '" data-s="1" value="' + esc(v) + '" style="width:150px">';
    } else return "";
    return h + '<button data-f="' + n + '" title="Favorito">' + (esFav(nombre) ? "★" : "☆") + "</button></div>";
  }
  function pintar() {
    if (!panel) return;
    var o = vars(), h = '<b>🎮 REX · trucos</b> <small>(' + esc(TECLA.n) + ' o F7 para cerrar)</small>' +
      '<div style="margin:6px 0"><button data-g="f"' + (grupo === "f" ? ' style="font-weight:bold"' : "") + '>Partida</button> ' +
      '<button data-g="sf"' + (grupo === "sf" ? ' style="font-weight:bold"' : "") + '>Sistema</button> ' +
      '<input id="rexFiltro" placeholder="Buscar (afecto, dinero…)" value="' + esc(filtro) + '" style="width:170px"></div>';
    if (!o) h += "<p>El juego aún no ha cargado. Empieza o carga una partida.</p>";
    else {
      var nombres = [], k;
      for (k in o) if (o.hasOwnProperty(k) && k.toLowerCase().indexOf(filtro.toLowerCase()) >= 0) nombres.push(k);
      nombres.sort(function (a, b) { return (FAV_ARRIBA ? esFav(b) - esFav(a) : 0) || (a < b ? -1 : a > b ? 1 : 0); });
      var cuerpo = "";
      for (var i = 0; i < nombres.length && i < 300; i++) cuerpo += fila(nombres[i], o[nombres[i]]);
      h += cuerpo || "<p>No hay variables" + (filtro ? " con ese nombre" : " todavía") + ".</p>";
    }
    panel.innerHTML = h;
    var f = document.getElementById("rexFiltro");
    f.oninput = function () { filtro = f.value; pintar(); var g = document.getElementById("rexFiltro"); g.focus(); g.selectionStart = g.selectionEnd = g.value.length; };
    var bs = panel.getElementsByTagName("button"), ins = panel.getElementsByTagName("input");
    for (var b = 0; b < bs.length; b++) bs[b].onclick = boton;
    for (var j = 0; j < ins.length; j++) if (ins[j].id !== "rexFiltro") ins[j].onchange = cambio;
  }
  function boton() {
    var g = this.getAttribute("data-g");
    if (g) { grupo = g; pintar(); return; }
    var fa = this.getAttribute("data-f");
    if (fa !== null) {
      var p = favoritos.indexOf(grupo + "." + fa);
      if (p >= 0) favoritos.splice(p, 1); else favoritos.push(grupo + "." + fa);
      try { localStorage.setItem(CLAVE_FAV, JSON.stringify(favoritos)); } catch (e) {}
      pintar(); return;
    }
    var o = vars(), n = this.getAttribute("data-n"); if (!o || n === null) return;
    if (this.getAttribute("data-b")) o[n] = !o[n];
    else o[n] = (+o[n] || 0) + (+this.getAttribute("data-d"));
    guardar(); pintar();
  }
  function cambio() {
    var o = vars(), n = this.getAttribute("data-n"); if (!o) return;
    if (this.getAttribute("data-s")) o[n] = this.value;
    else if (!isNaN(+this.value) && this.value !== "") o[n] = +this.value;
    guardar(); pintar();
  }
  function alternar() {
    if (panel) { panel.parentNode.removeChild(panel); panel = null; }
    else crear();
  }
  window.addEventListener("keydown", function (e) {
    if (esTecla(e)) { e.preventDefault(); e.stopPropagation(); alternar(); }
  }, true);
})();
