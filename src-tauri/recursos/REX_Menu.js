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

  // Lo elegido en REX › Ajustes (tecla, tamaño, posición…): REX lo escribe aquí al instalar y al cambiarlo.
  var AJ = /*REX_AJUSTES*/{};
  var TECLA = AJ.tecla || { c: 45, n: "Insert" };
  // F7 abre siempre: hay portátiles sin Insert.
  function esTecla(e) {
    if (e.keyCode === 118 && !e.ctrlKey && !e.altKey && !e.shiftKey) return true;
    return e.keyCode === TECLA.c && !!e.ctrlKey === !!TECLA.ctrl && !!e.altKey === !!TECLA.alt && !!e.shiftKey === !!TECLA.shift;
  }
  var NOMBRE_TECLA = TECLA.n === "F7" ? "F7" : TECLA.n + " o F7";
  var PAUSAR = AJ.pausar !== false, FAV_ARRIBA = AJ.favoritos !== false;
  var MAX_FILAS = 300;
  // Palabras para reconocer los valores por su nombre: REX las pone aquí (en el celular queda vacía).
  var PAL = /*REX_PALABRAS*/[];
  var st = { abierto: false, velocidad: 1, paredes: false, encuentros: true, recordar: false, panel: null, pestana: "general", filtro: "", errores: 0, favoritos: [],
    inmortal: false, cambios: 0, deshacer: [], fijos: [], foto: null, diff: [], anonimas: false, heroe: 0, cuadro: 0 };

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
        if (st.abierto && PAUSAR) return; // pausa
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
        try { cadaCuadro(); } catch (e) { if (st.errores++ < 3) log(e); }
      };
    });
  }
  // Fijados y «siempre llenas»: una vez por cuadro y sin crear objetos.
  function cadaCuadro() {
    if (!st.fijos.length && !st.inmortal) return;
    if (!enPartida()) return;
    for (var i = 0; i < st.fijos.length; i++) {
      var f = st.fijos[i], v = f.d.leer();
      if (v !== f.v && !(v !== null && typeof v === "object")) f.d.poner(f.v);
    }
    if (st.inmortal && ++st.cuadro >= 15) {
      st.cuadro = 0;
      var g = $gameParty.members();
      for (var j = 0; j < g.length; j++) if (!g[j].isDead()) { g[j].setHp(g[j].mhp); g[j].setMp(g[j].mmp); }
    }
  }
  if (typeof Game_Action !== "undefined") {
    enganchar(Game_Action.prototype, "executeHpDamage", function (original) {
      return function (target, value) {
        if (st.inmortal && value > 0 && target && target.isActor && target.isActor()) value = 0;
        return original.call(this, target, value);
      };
    });
  }
  // Otra partida: lo apuntado de la anterior ya no vale.
  function olvidar() { st.cambios = 0; st.deshacer = []; st.fijos = []; st.foto = null; st.diff = []; st.heroe = 0; }
  function guardado() {
    if (st.cambios) aviso("Partida guardada con tus cambios");
    st.cambios = 0; cabecera();
  }
  if (typeof DataManager !== "undefined") {
    ["loadGame", "setupNewGame"].forEach(function (n) {
      enganchar(DataManager, n, function (original) {
        return function () { olvidar(); return original.apply(this, arguments); };
      });
    });
    // MV responde true o false; MZ una promesa. Siempre se devuelve lo del juego.
    enganchar(DataManager, "saveGame", function (original) {
      return function () {
        var r = original.apply(this, arguments);
        if (r && typeof r.then === "function") r.then(guardado, function () { /* no se guardó */ });
        else if (r) guardado();
        return r;
      };
    });
  }
  if (typeof Scene_Title !== "undefined") {
    enganchar(Scene_Title.prototype, "start", function (original) {
      return function () { olvidar(); return original.apply(this, arguments); };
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
    if (!(typeof $gameParty !== "undefined" && $gameParty && typeof $gameParty.members === "function" &&
      typeof $dataSystem !== "undefined" && $dataSystem)) return false;
    // En el título ya existen los datos, pero lo que se cambie ahí se pierde.
    if (typeof $gameMap !== "undefined" && $gameMap && !($gameMap.mapId() > 0)) return false;
    if (typeof SceneManager === "undefined") return true;
    var fuera = [window.Scene_Boot, window.Scene_Title, window.Scene_Gameover], pila = SceneManager._stack || [];
    for (var i = 0; i < fuera.length; i++) {
      if (!fuera[i]) continue;
      if (SceneManager._scene instanceof fuera[i] || pila.indexOf(fuera[i]) >= 0) return false;
    }
    return true;
  }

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
  var vistas = {};
  // Devuelve {i: icono, o: orden, comun: no es un precio, color, tiempo…} o null.
  function categoria(nombre) {
    if (vistas.hasOwnProperty("_" + nombre)) return vistas["_" + nombre];
    var p = palabras(nombre), junto = p.join(""), r = null, ruido = false, i, j;
    for (i = 0; i < PAL.length; i++) {
      var c = PAL[i];
      if (!c[0]) { for (j = 0; j < p.length; j++) if (c[3].indexOf(p[j]) >= 0) ruido = true; continue; }
      if (r) continue;
      for (j = 0; j < c[2].length; j++) if (junto.indexOf(c[2][j]) >= 0) r = { i: c[0], o: i };
      for (j = 0; !r && j < p.length; j++) if (c[3].indexOf(p[j]) >= 0) r = { i: c[0], o: i };
    }
    if (r) r.comun = !ruido;
    vistas["_" + nombre] = r;
    return r;
  }

  /* ---------- un dato del juego: cómo se llama, cómo se lee y cómo se cambia ----------
   * Claves: "g" dinero, "v12" variable, "s5" interruptor, "Objeto3"/"Arma1"/"Armadura2",
   * "a1.lv" / hp / mp / tp / p0…p7 del héroe 1, "a1.k8" si sabe la habilidad 8. */
  function entre(v, a, b) { v = Math.floor(v); return v < a ? a : v > b ? b : v; }
  function tablaDe(tipo) { return tipo === "Objeto" ? $dataItems : tipo === "Arma" ? $dataWeapons : $dataArmors; }
  function dato(k) {
    var m;
    if (k === "g") return { n: "Dinero", leer: function () { return $gameParty.gold(); }, poner: function (v) { $gameParty.gainGold(Math.floor(v) - $gameParty.gold()); } };
    if ((m = /^v(\d+)$/.exec(k))) {
      var id = +m[1];
      if (!(id > 0 && id < $dataSystem.variables.length)) return null;
      return { n: $dataSystem.variables[id] || "Variable #" + id, leer: function () { return $gameVariables.value(id); }, poner: function (v) { $gameVariables.setValue(id, v); } };
    }
    if ((m = /^s(\d+)$/.exec(k))) {
      var s = +m[1];
      if (!(s > 0 && s < $dataSystem.switches.length)) return null;
      return { n: $dataSystem.switches[s] || "Interruptor #" + s, leer: function () { return $gameSwitches.value(s); }, poner: function (v) { $gameSwitches.setValue(s, !!v); } };
    }
    if ((m = /^(Objeto|Arma|Armadura)(\d+)$/.exec(k))) {
      var o = (tablaDe(m[1]) || [])[+m[2]];
      if (!o) return null;
      return { n: o.name, leer: function () { return $gameParty.numItems(o); }, poner: function (v) {
        var tope = typeof $gameParty.maxItems === "function" ? $gameParty.maxItems(o) : 99;
        $gameParty.gainItem(o, entre(v, 0, tope) - $gameParty.numItems(o));
      } };
    }
    if ((m = /^a(\d+)\.(lv|hp|mp|tp|p[0-7]|k\d+)$/.exec(k))) {
      var a = $gameActors.actor(+m[1]), q = m[2];
      if (!a) return null;
      var de = a.name() + " · ";
      if (q === "lv") return { n: de + "Nivel", leer: function () { return a.level; }, poner: function (v) {
        a.changeLevel(entre(v, 1, typeof a.maxLevel === "function" ? a.maxLevel() : 99), false); } };
      if (q === "hp") return { n: de + "Vida", leer: function () { return a.hp; }, poner: function (v) { a.setHp(entre(v, 1, a.mhp)); } };
      if (q === "mp") return { n: de + "Magia", leer: function () { return a.mp; }, poner: function (v) { a.setMp(entre(v, 0, a.mmp)); } };
      if (q === "tp") return { n: de + "TP", leer: function () { return a.tp; }, poner: function (v) { a.setTp(entre(v, 0, typeof a.maxTp === "function" ? a.maxTp() : 100)); } };
      if (q.charAt(0) === "p") {
        var i = +q.slice(1);
        return { n: de + nombreAtributo(i), leer: function () { return a.param(i); }, poner: function (v) { a.addParam(i, Math.floor(v) - a.param(i)); } };
      }
      var h = +q.slice(1);
      if (!$dataSkills[h]) return null;
      return { n: de + $dataSkills[h].name, leer: function () { return a.isLearnedSkill(h); }, poner: function (v) { if (v) a.learnSkill(h); else a.forgetSkill(h); } };
    }
    return null;
  }
  function nombreAtributo(i) {
    try { if (typeof TextManager !== "undefined" && TextManager.param(i)) return TextManager.param(i); } catch (e) { log(e); }
    return ["Vida máxima", "Magia máxima", "Ataque", "Defensa", "Ataque mágico", "Defensa mágica", "Agilidad", "Suerte"][i];
  }
  function ver(v) {
    if (v === true) return "Sí";
    if (v === false) return "No";
    if (v !== null && typeof v === "object") return Array.isArray(v) ? "(lista)" : "(conjunto de datos)";
    return String(v);
  }
  // Nunca cambia de tipo: texto sigue siendo texto, número sigue siendo número.
  function adaptar(antes, v) {
    if (antes !== null && typeof antes === "object") return undefined;
    if (typeof antes === "string") return String(v);
    if (typeof antes === "boolean") return !!v;
    if (String(v).replace(/\s/g, "") === "") return undefined;
    var n = Number(v);
    return isFinite(n) ? n : undefined;
  }
  function fijoDe(k) { for (var i = 0; i < st.fijos.length; i++) if (st.fijos[i].k === k) return st.fijos[i]; return null; }
  // Cambia varios a la vez (un solo «Deshacer»). Devuelve los que no quedaron como se pidió.
  function cambiar(pares) {
    var hechos = [], mal = [];
    for (var i = 0; i < pares.length; i++) {
      var k = pares[i][0], d = dato(k);
      if (!d) continue;
      var antes = d.leer(), v = adaptar(antes, pares[i][1]);
      if (v === undefined) { mal.push("No es un valor válido para " + d.n); continue; }
      if (v === antes) continue;
      d.poner(v);
      var quedo = d.leer(), f = fijoDe(k);
      if (quedo !== v) mal.push("El juego no lo aceptó: quedó en " + ver(quedo));
      if (f) f.v = quedo;
      if (quedo !== antes) hechos.push([k, antes]);
    }
    if (hechos.length) {
      st.deshacer.push(hechos); if (st.deshacer.length > 20) st.deshacer.shift();
      st.cambios++;
    }
    return mal;
  }
  function uno(k, v, texto) {
    var mal = cambiar([[k, v]]), d = dato(k);
    aviso(mal.length ? mal[0] : texto || d.n + ": " + ver(d.leer()));
  }
  function deshacer() {
    var u = st.deshacer.pop();
    if (!u) return aviso("Nada que deshacer");
    for (var i = u.length - 1; i >= 0; i--) {
      var d = dato(u[i][0]);
      if (!d) continue;
      d.poner(u[i][1]);
      var f = fijoDe(u[i][0]); if (f) f.v = d.leer();
    }
    if (st.cambios) st.cambios--;
    aviso("Cambio deshecho");
  }
  function fijar(k) {
    var f = fijoDe(k);
    if (f) { st.fijos.splice(st.fijos.indexOf(f), 1); return aviso("Suelto"); }
    var d = dato(k); if (!d) return;
    var v = d.leer();
    if (v !== null && typeof v === "object") return aviso("Ese no se puede fijar");
    st.fijos.push({ k: k, d: d, v: v }); aviso("Fijado en " + ver(v));
  }

  /* ---------- foto de los valores, para ver qué cambió ---------- */
  function foto() {
    var f = { g: $gameParty.gold() }, i, t, j, v;
    for (i = 1; i < $dataSystem.variables.length; i++) { v = $gameVariables.value(i); if (v === null || typeof v !== "object") f["v" + i] = v; }
    for (i = 1; i < $dataSystem.switches.length; i++) f["s" + i] = $gameSwitches.value(i);
    var tipos = ["Objeto", "Arma", "Armadura"];
    for (t = 0; t < 3; t++) {
      var d = tablaDe(tipos[t]) || [];
      for (i = 1; i < d.length; i++) if (d[i] && $gameParty.numItems(d[i]) > 0) f[tipos[t] + i] = $gameParty.numItems(d[i]);
    }
    var g = $gameParty.members();
    for (i = 0; i < g.length; i++) {
      var a = "a" + g[i].actorId() + ".";
      f[a + "lv"] = g[i].level; f[a + "hp"] = g[i].hp; f[a + "mp"] = g[i].mp; f[a + "tp"] = g[i].tp;
      for (j = 0; j < 8; j++) f[a + "p" + j] = g[i].param(j);
    }
    return f;
  }
  var ES_OBJETO = /^(Objeto|Arma|Armadura)\d/;
  function diferencias(antes, ahora) {
    var r = [], k;
    for (k in ahora) {
      if (k in antes) { if (antes[k] !== ahora[k]) r.push([k, antes[k], ahora[k]]); }
      else if (ES_OBJETO.test(k)) r.push([k, 0, ahora[k]]);
    }
    for (k in antes) if (ES_OBJETO.test(k) && !(k in ahora)) r.push([k, antes[k], 0]);
    return r.slice(0, 60);
  }
  function esc(s) {
    return String(s === null || s === undefined ? "" : s).replace(/[&<>"]/g, function (c) {
      return { "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" }[c];
    });
  }
  function quitar(n) { if (n && n.parentNode) n.parentNode.removeChild(n); }
  function aviso(t) {
    try {
      quitar(document.querySelector(".rexm-aviso")); // uno a la vez, o se montan
      var a = document.createElement("div"); a.className = "rexm-aviso"; a.textContent = t;
      document.body.appendChild(a); setTimeout(function () { quitar(a); }, 1800);
    } catch (e) { log(e); }
  }
  function atributos(datos) { var d = ""; for (var k in datos) d += " data-" + k + '="' + esc(datos[k]) + '"'; return d; }
  function boton(clase, datos, texto) { return '<button class="b ' + clase + '"' + atributos(datos) + ">" + texto + "</button>"; }
  // Sí/No es un interruptor; el texto queda solo para lectores de pantalla.
  function siNo(v, datos) {
    return '<button class="sw' + (v ? " si" : "") + '"' + atributos(datos) + ' aria-pressed="' + !!v + '" aria-label="' + (v ? "Sí" : "No") + '"></button>';
  }
  function explica(t) { return '<p class="explica">' + t + "</p>"; }

  // CSS sin `inset`, `min()`, `gap` ni `place-items`: en Chromium viejo esas reglas se
  // ignoraban y el menú salía vacío o de tamaño 0 ("menú en blanco").
  var CSS = [
    "#rexm{position:fixed;top:0;left:0;right:0;bottom:0;z-index:2147483000;display:-webkit-box;display:-webkit-flex;display:flex;-webkit-align-items:center;align-items:center;-webkit-justify-content:center;justify-content:center;background:rgba(0,0,0,.45);font:15px/1.35 'Segoe UI',Roboto,Arial,sans-serif;color:#ececea}",
    "#rexm .caja{width:620px;max-width:94%;max-height:94%;display:-webkit-flex;display:flex;-webkit-flex-direction:column;flex-direction:column;background:#17181a;border-radius:6px;overflow:hidden}",
    "#rexm *{box-sizing:border-box} #rexm button,#rexm input{width:auto;margin:0;display:inline-block;text-transform:none;letter-spacing:normal;vertical-align:middle;font:inherit;text-shadow:none;box-shadow:none}",
    "#rexm header{display:-webkit-flex;display:flex;-webkit-flex-shrink:0;flex-shrink:0;-webkit-align-items:center;align-items:center;min-height:52px;padding:6px 18px;border-bottom:1px solid #2c2e31}",
    "#rexm header b{font-size:17px;font-weight:600;-webkit-flex:1;flex:1} #rexm header>*{margin-left:12px} #rexm header b{margin-left:0} #rexm header small{color:#9a9ca0;font-size:13px}",
    "#rexm nav{display:-webkit-flex;display:flex;-webkit-flex-wrap:wrap;flex-wrap:wrap;-webkit-flex-shrink:0;flex-shrink:0;padding:0 18px;border-bottom:1px solid #2c2e31} #rexm nav:empty{display:none}",
    "#rexm nav button{background:none;border:0;border-bottom:2px solid transparent;border-radius:0;color:#9a9ca0;padding:9px 0;margin-right:22px;cursor:pointer} #rexm nav button.on{color:#ececea;border-bottom-color:#ececea}",
    "#rexm .b{background:none;border:1px solid #46494e;color:#ececea;border-radius:6px;padding:6px 12px;min-height:34px;cursor:pointer} #rexm .b:hover{background:#26282b}",
    "#rexm .b.p,#rexm .b.si{background:#ececea;border-color:#ececea;color:#17181a;font-weight:600}",
    "#rexm .sw{position:relative;-webkit-flex-shrink:0;flex-shrink:0;width:38px;height:22px;padding:0;border:0;border-radius:11px;background:#45484d;cursor:pointer}",
    "#rexm .sw:after{content:'';position:absolute;left:2px;top:2px;width:18px;height:18px;border-radius:9px;background:#d9d9d7} #rexm .sw.si{background:#f0b429} #rexm .sw.si:after{left:18px;background:#17181a}",
    "#rexm button:focus,#rexm input:focus{outline:2px solid #ececea;outline-offset:1px}",
    "#rexm .cuerpo{overflow:auto;padding-bottom:8px;-webkit-flex:1;flex:1;min-height:96px}",
    "#rexm .fila{display:-webkit-flex;display:flex;-webkit-align-items:center;align-items:center;min-height:48px;padding:6px 18px}",
    "#rexm .fila>*{margin-left:8px} #rexm .fila>span{margin-left:0;-webkit-flex:1;flex:1;min-width:0;overflow:hidden;text-overflow:ellipsis;white-space:nowrap} #rexm .fila small{color:#9a9ca0;font-size:13px;margin-right:6px} #rexm .fila>span>small.nota{display:block;white-space:normal}",
    "#rexm input{background:#0f1011;border:1px solid #46494e;color:#ececea;border-radius:6px;padding:6px 8px;width:96px}",
    "#rexm input.buscar{display:block;width:calc(100% - 36px);margin:10px 18px 4px}",
    "#rexm .titulo{color:#9a9ca0;font-size:13px;margin:0;padding:16px 18px 4px}",
    "#rexm .opcion{width:100%;border:0;background:none;color:#ececea;text-align:left;cursor:pointer} #rexm .opcion:hover{background:#26282b} #rexm .opcion>span{white-space:normal}",
    "#rexm .explica{color:#9a9ca0;font-size:13px;margin:0;padding:6px 18px 4px} #rexm .fallo{color:#ef7a6d}",
    "#rexm .pie{display:-webkit-flex;display:flex;-webkit-flex-shrink:0;flex-shrink:0;-webkit-align-items:center;align-items:center;min-height:52px;padding:8px 18px;border-top:1px solid #2c2e31} #rexm .pie:empty{display:none}",
    "#rexm .pie small{color:#9a9ca0;font-size:13px;-webkit-flex:1;flex:1} #rexm .pie>*{margin-left:8px} #rexm .pie small{margin-left:0}",
    ".rexm-aviso{position:fixed;left:50%;bottom:72px;-webkit-transform:translateX(-50%);transform:translateX(-50%);z-index:2147483001;background:#26282b;border:1px solid #46494e;color:#ececea;padding:8px 16px;border-radius:6px;font:14px 'Segoe UI',Arial,sans-serif}"
  ].concat(
    "#rexm .estrella{border-color:transparent;padding:6px 8px;color:#9a9ca0} #rexm .estrella.si{background:none;border-color:transparent;color:#f0b429;font-weight:400}",
    "#rexm{-webkit-justify-content:" + ({ izq: "flex-start", der: "flex-end" }[AJ.posicion] || "center") + ";justify-content:" + ({ izq: "flex-start", der: "flex-end" }[AJ.posicion] || "center") + "}",
    "#rexm .caja{margin:0 14px;zoom:" + (AJ.tamano || 100) / 100 + ";background:rgba(23,24,26," + (AJ.opacidad || 100) / 100 + ")}",
    // Sin pausa se sigue jugando con el menú abierto: el fondo no oscurece ni tapa los clics.
    PAUSAR ? "" : "#rexm{background:none;pointer-events:none} #rexm .caja{pointer-events:auto}"
  ).join("\n");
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
  var SIN_PARTIDA = "Empieza o carga una partida para usar los trucos.";
  function hielo(k) { var f = !!fijoDe(k); return boton(f ? "si" : "", { fijar: k }, f ? "Fijo" : "Fijar"); }
  function caja(k, v) { return '<input data-k="' + k + '" value="' + esc(v) + '">'; }
  // Una fila para cualquier dato: nombre, cómo cambiarlo, «Fijar» y (si toca) ★.
  function fila(k, etiqueta, extra) {
    var d = dato(k); if (!d) return "";
    var v = d.leer(), n = etiqueta || d.n, h = '<div class="fila"><span title="' + esc(n) + '">' + (/^[vs]\d/.test(k) ? "<small>#" + k.slice(1) + "</small>" : "") + esc(n) + "</span>";
    if (typeof v === "boolean") h += siNo(v, { alt: k }) + hielo(k);
    else if (v !== null && typeof v === "object") h += "<small>" + ver(v) + "</small>";
    else h += caja(k, v) + (extra || "") + hielo(k);
    return h + (/^(v|s|Objeto|Arma|Armadura)\d/.test(k) ? estrella(k) : "") + "</div>";
  }
  function seccion(titulo, filas) { return filas ? '<p class="titulo">' + titulo + "</p>" + filas : ""; }
  function loQueCambio() {
    var h = "";
    for (var i = 0; i < st.diff.length; i++) {
      var k = st.diff[i][0], d = dato(k);
      if (d) h += '<div class="fila"><span>' + esc(d.n) + "</span><small>" + esc(ver(st.diff[i][1])) + " → <b>" + esc(ver(st.diff[i][2])) + "</b></small>" + hielo(k) + "</div>";
    }
    return seccion("Lo que acaba de cambiar", h) || explica("Cierra el menú, haz algo en el juego y vuelve a abrirlo: aquí sale qué cambió.");
  }
  function losFijados() {
    var h = "";
    for (var i = 0; i < st.fijos.length; i++) {
      var f = st.fijos[i];
      h += '<div class="fila"><span>' + esc(f.d.n) + "</span><small>" + esc(ver(f.v)) + "</small>" + boton("", { fijar: f.k }, "Soltar") + "</div>";
    }
    if (st.fijos.length > 1) h += '<div class="fila"><span></span>' + boton("", { a: "soltar" }, "Soltar todos") + "</div>";
    return seccion("Fijados", h);
  }
  function loComun() {
    var l = [];
    for (var i = 1; i < $dataSystem.variables.length; i++) {
      var c = $dataSystem.variables[i] && categoria($dataSystem.variables[i]), v = c && c.comun ? $gameVariables.value(i) : null;
      if (typeof v === "number") l.push([c.o, i]);
    }
    l.sort(function (a, b) { return a[0] - b[0] || a[1] - b[1]; });
    var h = fila("g", "Dinero", boton("", { a: "oro" }, "Poner") + boton("", { a: "oro+" }, "+10 000"));
    for (var j = 0; j < l.length && j < 30; j++) h += fila("v" + l[j][1]);
    return seccion("Lo más usado", h);
  }
  // Si lo buscado es un número: todo lo que VALE eso ahora, tenga nombre o no.
  function valenEso() {
    if (!/^-?\d+(\.\d+)?$/.test(st.filtro)) return "";
    var f = foto(), n = +st.filtro, h = "", c = 0;
    for (var k in f) if (f[k] === n && c < 100) { h += fila(k); c++; }
    return seccion("Lo que vale " + esc(st.filtro) + " ahora", h);
  }
  function habilidades(a) {
    var h = buscador("Buscar habilidad…"), c = 0;
    for (var i = 1; i < $dataSkills.length && c < 100; i++) {
      var x = $dataSkills[i];
      if (!x || !x.name || (st.filtro && String(x.name).toLowerCase().indexOf(st.filtro) < 0)) continue;
      var k = "a" + a.actorId() + ".k" + i, sabe = a.isLearnedSkill(i);
      h += '<div class="fila"><span>' + esc(x.name) + "</span>" + siNo(sabe, { alt: k }) + "</div>";
      c++;
    }
    return h;
  }
  var PESTANAS = {
    general: function () {
      if (!enPartida()) return explica(SIN_PARTIDA);
      objetosVisibles = [];
      var h = "";
      h += losFijados() + loQueCambio() + favoritosArriba() + loComun();
      h += '<p class="titulo">Ayudas</p>';
      h += '<div class="fila"><span>Curar a todo el grupo</span>' + boton("", { a: "curar" }, "Curar") + "</div>";
      h += '<div class="fila"><span>Subir un nivel a todo el grupo</span>' + boton("", { a: "nivel" }, "+1 nivel") + "</div>";
      h += '<div class="fila"><span>Vida y magia siempre llenas<small class="nota">Apágalo si la historia pide perder un combate</small></span>' + siNo(st.inmortal, { a: "inmortal" }) + "</div>";
      if ($gameParty.inBattle && $gameParty.inBattle()) h += '<div class="fila"><span>Dejar a los enemigos con 1 de vida</span>' + boton("", { a: "uno" }, "Hacer") + "</div>";
      h += '<div class="fila"><span>Velocidad del juego</span>';
      for (var v = 1; v <= 3; v++) h += boton(st.velocidad === v ? "si" : "", { vel: v }, "x" + v);
      h += "</div>";
      h += '<div class="fila"><span>Atravesar paredes</span>' + siNo(st.paredes, { a: "paredes" }) + "</div>";
      h += '<div class="fila"><span>Combates aleatorios</span>' + siNo(st.encuentros, { a: "encuentros" }) + "</div>";
      if (nodo && carpetaPlugins()) h += '<div class="fila"><span>Recordar estas ayudas<small class="nota">Velocidad, paredes, combates y vida llena, al abrir el juego</small></span>' + siNo(st.recordar, { a: "recordar" }) + "</div>";
      return h;
    },
    grupo: function () {
      if (!enPartida()) return explica(SIN_PARTIDA);
      var g = $gameParty.members(), h = "";
      for (var i = 0; i < g.length; i++) {
        var a = g[i], id = a.actorId(), p = "a" + id + ".";
        h += '<p class="titulo">' + esc(a.name()) + "</p>";
        h += fila(p + "lv", "Nivel") + fila(p + "hp", "Vida (de " + a.mhp + ")") + fila(p + "mp", "Magia (de " + a.mmp + ")") + fila(p + "tp", "TP");
        for (var j = 0; j < 8; j++) h += fila(p + "p" + j, nombreAtributo(j));
        h += '<div class="fila"><span></span>' + boton("", { curar: id }, "Curar") + boton(st.heroe === id ? "si" : "", { hab: id }, "Habilidades") + "</div>";
        if (st.heroe === id) h += habilidades(a);
      }
      return h;
    },
    objetos: function () {
      if (!enPartida()) return explica(SIN_PARTIDA);
      var lista = primeroFavoritos(objetosDelJuego(), claveObjeto), h = buscador("Buscar objeto o número…");
      objetosVisibles = lista.slice(0, 200);
      h += valenEso();
      for (var i = 0; i < objetosVisibles.length; i++) {
        h += filaObjeto(i);
      }
      if (lista.length > 200) h += explica("Mostrando 200 de " + lista.length + "; escribe para filtrar.");
      if (!lista.length) h += explica("Nada con ese nombre.");
      return h;
    },
    variables: function () { return lista("variables"); },
    interruptores: function () { return lista("interruptores"); },
    tecnologias: function () {
      var t = tec();
      if (!t || !t.tecnologias || !t.tecnologias.length) return explica("No hay ninguna elegida. En REX, abre la ficha del juego y marca las que quieras.");
      var h = explica("Las de AMD se cambian en Adrenalin (Alt+R).");
      for (var i = 0; i < t.tecnologias.length; i++) {
        var x = t.tecnologias[i], prog = x.id === "magpie" ? t.magpie : x.id === "lossless" ? t.lossless : null;
        var abierto = prog && procesosAbiertos[base(prog)];
        h += '<div class="fila"><span>' + esc(x.nombre) + "</span>" +
          (prog ? "<small>" + (abierto ? "Abierto" : "Cerrado") + "</small>" + siNo(abierto, { prog: x.id })
            : "<small>" + (x.id === "optiscaler" ? "menú con la tecla Inicio" : "en Adrenalin") + "</small>") + "</div>";
      }
      return h;
    }
  };
  /* ---------- favoritos (⭐): "v12" variable, "s5" interruptor, "Objeto3" objeto ---------- */
  function claveObjeto(o) { return o.tipo + o.x.id; }
  function esFavorito(k) { return st.favoritos.indexOf(k) >= 0; }
  function estrella(k) { return boton("estrella" + (esFavorito(k) ? " si" : ""), { fav: k }, esFavorito(k) ? "★" : "☆"); }
  function primeroFavoritos(l, clave) {
    if (!FAV_ARRIBA || !st.favoritos.length) return l;
    var si = [], no = [];
    for (var i = 0; i < l.length; i++) (esFavorito(clave(l[i])) ? si : no).push(l[i]);
    return si.concat(no);
  }
  function filaObjeto(i) {
    var o = objetosVisibles[i], k = claveObjeto(o);
    return fila(k, o.x.name + " (" + o.tipo + ")", boton("", { mas: k, n: 1 }, "+1") + boton("", { mas: k, n: 10 }, "+10"));
  }
  // Los favoritos, en lo primero que se ve al abrir el menú.
  function favoritosArriba() {
    if (!FAV_ARRIBA || !st.favoritos.length) return "";
    var h = "", todos = objetosDelJuego();
    for (var i = 0; i < st.favoritos.length; i++) {
      var k = st.favoritos[i], id = +k.slice(1);
      if (/^[vs]\d+$/.test(k) && id) h += fila(k);
      else for (var j = 0; j < todos.length; j++) if (claveObjeto(todos[j]) === k) { objetosVisibles.push(todos[j]); h += filaObjeto(objetosVisibles.length - 1); break; }
    }
    return seccion("Tus favoritos", h);
  }
  function buscador(ph) { return '<input class="buscar" id="rexFiltro" placeholder="' + ph + '" value="' + esc(st.filtro) + '">'; }
  function lista(tipo) {
    if (!enPartida()) return explica(SIN_PARTIDA);
    var nombres = (tipo === "variables" ? $dataSystem.variables : $dataSystem.switches) || [];
    var filas = [], ids = [], letra = tipo === "variables" ? "v" : "s";
    for (var id = 1; id < nombres.length; id++) {
      var n = nombres[id] || "";
      if ((!n && !st.anonimas && String(id) !== st.filtro) || (st.filtro && String(n).toLowerCase().indexOf(st.filtro) < 0 && String(id) !== st.filtro)) continue;
      ids.push(id);
    }
    ids = primeroFavoritos(ids, function (x) { return letra + x; }).slice(0, MAX_FILAS);
    for (var i = 0; i < ids.length; i++) filas.push(fila(letra + ids[i]));
    return explica(tipo === "variables" ? "Guardan cosas como el afecto, la misión o los días." : "Encienden o apagan cosas de la historia. Cámbialos con cuidado.") +
      buscador("Buscar por nombre o número…") +
      '<div class="fila"><span>Ver también los que no tienen nombre</span>' + siNo(st.anonimas, { a: "anonimas" }) + "</div>" +
      (tipo === "variables" ? valenEso() : "") + (filas.join("") || explica("Nada con ese nombre."));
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
  var CLAVE_FAV = "rex_menu_favoritos_" + location.pathname;
  function guardarCheats() {
    var d = carpetaPlugins();
    // Sin carpeta (en el celular) al menos se recuerdan los favoritos.
    if (!d) { try { localStorage.setItem(CLAVE_FAV, JSON.stringify(st.favoritos)); } catch (e) { log(e); } return; }
    try {
      var previo = leerJson(CHEATS) || {};
      previo.favoritos = st.favoritos;
      previo.recordar = st.recordar; previo.velocidad = st.velocidad; previo.paredes = st.paredes; previo.encuentros = st.encuentros; previo.inmortal = st.inmortal;
      require("fs").writeFileSync(require("path").join(d, CHEATS), JSON.stringify(previo, null, 2));
    } catch (e) { log(e); }
  }
  var recordados = leerJson(CHEATS);
  if (recordados) {
    if (Array.isArray(recordados.favoritos)) st.favoritos = recordados.favoritos.map(String);
    st.recordar = recordados.recordar === true;
    if (st.recordar) {
      var vel = +recordados.velocidad;
      st.velocidad = vel >= 1 && vel <= 3 ? vel : 1;
      st.paredes = recordados.paredes === true;
      st.encuentros = recordados.encuentros !== false;
      st.inmortal = recordados.inmortal === true;
    }
  }
  if (!st.favoritos.length) try { st.favoritos = JSON.parse(localStorage.getItem(CLAVE_FAV) || "[]"); } catch (e) { log(e); }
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

  /* ---------- la otra mitad del menú: la ventana de REX con las partidas guardadas ----------
   * Se le avisa con un archivo en la carpeta temporal; REX lo borra cuando lo atiende. */
  function avisarREX(nombre) {
    var d = carpetaPlugins(); if (!d) return null;
    var f = require("path").join(require("os").tmpdir(), nombre);
    require("fs").writeFileSync(f, JSON.stringify({ dir: d, t: Date.now() / 1000 }));
    return f;
  }
  function abrirPartidas() {
    var fs, f;
    try { fs = require("fs"); f = avisarREX("rex_menu_abrir.json"); } catch (e) { log(e); }
    if (!f) return aviso("No pude llamar a REX. Ábrelo y entra en Trucos.");
    aviso("Abriendo tus partidas guardadas…");
    var veces = 0, reloj = setInterval(function () {
      if (!fs.existsSync(f)) { clearInterval(reloj); return cerrar(); }
      if (++veces < 12) return;
      clearInterval(reloj);
      try { fs.unlinkSync(f); } catch (e) { log(e); }
      aviso("REX no está abierto. Ábrelo y vuelve a pulsar aquí.");
    }, 250);
  }
  try { avisarREX("rex_menu_vivo.json"); } catch (e) { log(e); }

  /* ---------- panel ---------- */
  var NOMBRES = [["general", "General"], ["grupo", "Grupo"], ["objetos", "Objetos"], ["variables", "Variables"], ["interruptores", "Interruptores"], ["tecnologias", "Tecnologías"]];
  // Lo primero al abrir: con cuál de los dos menús trabajar. En el celular no hay ventana de REX y no se pregunta.
  var HAY_DOS = !!carpetaPlugins();
  function elegir() {
    function opcion(a, n, titulo, texto) {
      return '<button class="fila opcion" data-a="' + a + '"><span>' + titulo + '<small class="nota">' + texto + "</small></span><small>" + n + "</small></button>";
    }
    return '<p class="titulo">¿Qué quieres hacer?</p>' +
      opcion("vivo", 1, "Cambiar ahora", "Lo ves al momento. Después guarda la partida.") +
      opcion("partida", 2, "Cambiar mi partida guardada", "Se abre en la ventana de REX, con copia por si acaso.");
  }
  function escoger(vivo) { if (vivo) { st.elegir = false; pintar(); } else abrirPartidas(); }
  // El pie fijo: cuántos cambios faltan por guardar, deshacer y guardar.
  function cabecera() {
    var e = st.panel && st.panel.querySelector(".pie"); if (!e) return;
    e.innerHTML = st.elegir || !enPartida() ? "" :
      "<small>" + (st.cambios ? st.cambios + (st.cambios === 1 ? " cambio" : " cambios") + " sin guardar" : "") + "</small>" +
      (st.deshacer.length ? boton("", { a: "deshacer" }, "Deshacer") : "") + boton("p", { a: "guardar" }, "Guardar partida");
    var m = st.panel.querySelector(".menus"); if (m) m.style.display = HAY_DOS && !st.elegir ? "" : "none";
  }
  function pintar() {
    var p = st.panel; if (!p) return;
    cabecera();
    var nav = "";
    for (var i = 0; i < NOMBRES.length; i++) nav += '<button class="' + (st.pestana === NOMBRES[i][0] ? "on" : "") + '" data-tab="' + NOMBRES[i][0] + '">' + NOMBRES[i][1] + "</button>";
    p.querySelector("nav").innerHTML = st.elegir ? "" : nav;
    var c = p.querySelector(".cuerpo"), html;
    if (st.elegir) { c.innerHTML = elegir(); return; }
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
    if (d.a === "vivo" || d.a === "partida") return escoger(d.a === "vivo");
    if (d.a === "menus") { st.elegir = true; return pintar(); }
    if (d.tab) { st.pestana = d.tab; st.filtro = ""; if (d.tab === "tecnologias") revisarProcesos(); return pintar(); }
    if (d.vel) { st.velocidad = +d.vel; aviso("Velocidad x" + d.vel); if (st.recordar) guardarCheats(); return pintar(); }
    if (d.fav) {
      var q = st.favoritos.indexOf(d.fav);
      if (q >= 0) st.favoritos.splice(q, 1); else st.favoritos.push(d.fav);
      guardarCheats(); aviso(q >= 0 ? "Quitado de favoritos" : "En favoritos"); return pintar();
    }
    if (d.prog) return alternarPrograma(d.prog);
    var repintar = true;
    seguro(function () {
      if (d.alt) { var x = dato(d.alt); if (x) uno(d.alt, !x.leer()); }
      else if (d.mas) { var y = dato(d.mas); if (y) uno(d.mas, y.leer() + +d.n); }
      else if (d.fijar) fijar(d.fijar);
      else if (d.hab) { st.heroe = st.heroe === +d.hab ? 0 : +d.hab; st.filtro = ""; }
      else if (d.curar) { $gameActors.actor(+d.curar).recoverAll(); st.cambios++; aviso("Curado"); }
      else switch (d.a) {
        case "oro": {
          var campo = st.panel.querySelector('input[data-k="g"]');
          if (campo) ponerCampo(campo);
          break;
        }
        case "oro+": uno("g", $gameParty.gold() + 10000); break;
        case "curar": $gameParty.members().forEach(function (a) { a.recoverAll(); }); st.cambios++; aviso("Grupo curado"); break;
        case "nivel":
          cambiar($gameParty.members().map(function (a) {
            var tope = typeof a.maxLevel === "function" ? a.maxLevel() : 99;
            return ["a" + a.actorId() + ".lv", a.level < tope ? a.level + 1 : a.level];
          }));
          aviso("+1 nivel"); break;
        case "uno":
          $gameTroop.members().forEach(function (e) { if (!e.isDead()) e.setHp(1); });
          aviso("Enemigos con 1 de vida"); break;
        case "deshacer": deshacer(); break;
        case "soltar": st.fijos = []; aviso("Todo suelto"); break;
        case "guardar": repintar = false; abrirGuardar(); break;
        case "anonimas": st.anonimas = !st.anonimas; break;
        case "inmortal": st.inmortal = !st.inmortal; if (st.recordar) guardarCheats(); break;
        case "paredes": st.paredes = !st.paredes; if (st.recordar) guardarCheats(); break;
        case "encuentros": st.encuentros = !st.encuentros; if (st.recordar) guardarCheats(); break;
        case "recordar": st.recordar = !st.recordar; guardarCheats(); aviso(st.recordar ? "REX los pondrá solos la próxima vez" : "Ya no se recuerdan"); break;
        default: repintar = false;
      }
    });
    if (repintar) pintar();
  }
  // La pantalla de guardar del propio juego: el jugador elige el hueco.
  function abrirGuardar() {
    var no = "";
    if (typeof Scene_Save === "undefined" || typeof Scene_Map === "undefined" || !(SceneManager._scene instanceof Scene_Map)) no = "Vuelve al mapa";
    else if (cambiandoEscena() || $gameMap.isEventRunning()) no = "Hay una escena en marcha";
    else if (!$gameSystem.isSaveEnabled()) no = "Aquí el juego no deja guardar";
    if (no) return aviso(no + ": guarda un poco más adelante desde el juego.");
    cerrar(); SceneManager.push(Scene_Save);
  }
  // Enter o salir de la caja. Si ya está así no dice nada (los dos eventos llegan seguidos).
  function ponerCampo(campo) {
    seguro(function () {
      var k = campo.getAttribute("data-k"), d = dato(k);
      if (!d) return;
      var antes = d.leer();
      if (String(antes) === campo.value) return;
      if (adaptar(antes, campo.value) === undefined) { aviso("Escribe un número"); campo.value = antes; return; }
      uno(k, campo.value);
      campo.value = d.leer(); cabecera();
    });
  }
  var EVENTOS = ["change", "keydown", "keyup", "keypress", "mousedown", "mouseup", "mousemove", "pointerdown", "pointerup", "touchstart", "touchend", "wheel", "click"];
  function abrir() {
    if (st.panel || !document.body) return;
    ponerCss();
    var p = document.createElement("div"); p.id = "rexm";
    p.innerHTML = '<div class="caja"><header><b>Trucos</b><small>' + esc(NOMBRE_TECLA) + " para cerrar</small>" + boton("menus", { a: "menus" }, "Cambiar de menú") + boton("", { cerrar: 1 }, "Cerrar") + '</header><nav></nav><div class="cuerpo"></div><div class="pie"></div></div>';
    // Que el juego no reciba las teclas ni los clics del menú.
    EVENTOS.forEach(function (ev) {
      p.addEventListener(ev, function (e) {
        if ((ev === "keydown" || ev === "keyup") && esTecla(e)) return;
        e.stopPropagation();
        if (ev === "click") {
          var t = e.target;
          while (t && t !== p && !(t.getAttribute && t.getAttribute("data-cerrar"))) t = t.parentNode;
          if (e.target === p || (t && t !== p)) return cerrar();
          accion(e);
        }
        if ((ev === "change" || (ev === "keydown" && e.keyCode === 13)) && e.target.getAttribute && e.target.getAttribute("data-k")) ponerCampo(e.target);
        if (ev === "keydown" && e.keyCode === 27) cerrar();
      });
    });
    document.body.appendChild(p); st.panel = p; st.abierto = true; st.elegir = HAY_DOS;
    seguro(function () { st.diff = st.foto && enPartida() ? diferencias(st.foto, foto()) : []; });
    pintar();
  }
  function cerrar() {
    try { if (st.panel && enPartida()) st.foto = foto(); } catch (e) { log(e); }
    quitar(st.panel); st.panel = null; st.abierto = false;
    try { if (typeof Input !== "undefined" && Input.clear) Input.clear(); } catch (e) { log(e); }
    try { if (typeof TouchInput !== "undefined" && TouchInput.clear) TouchInput.clear(); } catch (e) { log(e); }
  }
  document.addEventListener("keydown", function (e) {
    // 49 y 50: «1» y «2» (97 y 98, en el teclado numérico).
    var n = e.keyCode > 96 ? e.keyCode - 96 : e.keyCode - 48;
    if (st.abierto && st.elegir && !e.repeat && (n === 1 || n === 2)) { e.preventDefault(); e.stopPropagation(); return escoger(n === 1); }
    if (!esTecla(e) || e.repeat) return;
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
      a.innerHTML = "REX: pulsa <b>" + esc(TECLA.n) + "</b> o <b>F7</b> para abrir los trucos" + (st.recordar ? ". Ya están puestos los que guardaste." : "");
      document.body.appendChild(a); setTimeout(function () { quitar(a); }, 8000);
    } catch (e) { log(e); }
  }, 2500);
})();
