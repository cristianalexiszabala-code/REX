//=============================================================================
// Testigo.js — juega solo y anota en testigo.jsonl lo que se ve en pantalla.
// Lo usa la prueba automática de REX. ES5 (los MV viejos no entienden más). CAZU
//=============================================================================
(function () {
  var fs = typeof require === "function" ? require("fs") : null, path = fs && require("path");
  var archivo = fs && path.join(path.dirname(process.mainModule.filename), "..", "testigo.jsonl");
  function anotar(que, valor) {
    var l = JSON.stringify({ que: que, valor: valor });
    if (fs) fs.appendFileSync(archivo, l + "\n"); else console.log("TESTIGO " + l);
  }
  window.addEventListener("error", function (e) { anotar("error", String(e.message) + " " + e.filename + ":" + e.lineno); });
  var pintarError = Graphics.printError;
  Graphics.printError = function (n, m) { anotar("error", n + ": " + m); return pintarError.apply(this, arguments); };

  // Si el juego se queda parado, anota en qué estaba (los relojes siguen aunque la pantalla no se mueva).
  window.addEventListener("keydown", function (e) { anotar("tecla", e.keyCode); }, true);
  var cuadros = 0; (function cuadro() { cuadros++; requestAnimationFrame(cuadro); })();
  function prueba(f) { try { return f(); } catch (e) { return "error: " + e.message; } }
  var veces = 0, reloj = setInterval(function () {
    if (hecho || ++veces > 3) { clearInterval(reloj); return; }
    var s = SceneManager._scene;
    anotar("parado", {
      escena: prueba(function () { return s.constructor.name; }), empezo: SceneManager._sceneStarted, cambia: SceneManager.isSceneChanging(), ocupada: prueba(function () { return s.isBusy(); }),
      mapa: prueba(function () { return DataManager.isMapLoaded(); }), imagenes: prueba(function () { return ImageManager.isReady(); }), detenido: SceneManager._stopped, cuadros: cuadros, pasos: Graphics.frameCount, tick: tick,
      mensaje: prueba(function () { return $gameMessage.isBusy(); }), evento: prueba(function () { return $gameMap.isEventRunning(); }), oculto: document.hidden, foco: document.hasFocus(),
      menu: prueba(function () { return window.REX_MENU ? REX_MENU.estado.abierto : null; }), corrector: prueba(function () { return window.REX_CORREGIR ? REX_CORREGIR.estado.abierto : null; }), sobre: prueba(function () { return !!document.getElementById("rexm") + "/" + !!document.getElementById("rexc"); })
    });
  }, 20000);

  // Título: con partida guardada la carga; si no, juego nuevo.
  var inicio = Scene_Title.prototype.start;
  Scene_Title.prototype.start = function () {
    inicio.call(this);
    anotar("titulo", $dataSystem.gameTitle);
    var yo = this;
    setTimeout(function () {
      if (DataManager.isThisGameFile(1)) {
        var ok = DataManager.loadGame(1);
        anotar("cargada", ok);
        if (ok) { $gamePlayer.reserveTransfer($gameMap.mapId(), $gamePlayer.x, $gamePlayer.y); $gamePlayer.requestMapReload(); SceneManager.goto(Scene_Map); }
      } else yo.commandNewGame();
    }, 800);
  };
  // Lo que se dibuja de verdad en el cuadro de diálogo.
  var empezar = Window_Message.prototype.startMessage;
  Window_Message.prototype.startMessage = function () {
    empezar.call(this);
    anotar("dialogo", this._textState.text.replace(/\x1b/g, "\\"));
  };
  var opciones = Window_ChoiceList.prototype.start;
  Window_ChoiceList.prototype.start = function () {
    opciones.call(this);
    anotar("opciones", $gameMessage.choices().slice());
    var w = this; setTimeout(function () { w.processOk(); }, 500);
  };
  // Pasa los diálogos solo.
  var pulso = 0;
  Window_Message.prototype.isTriggered = function () { return ++pulso % 20 === 0; };
  var tick = 0, hecho = false, act = Scene_Map.prototype.update;
  Scene_Map.prototype.update = function () {
    act.call(this);
    if (!hecho && ++tick > 90 && !$gameMessage.isBusy() && !$gameMap.isEventRunning() && !SceneManager.isSceneChanging()) {
      hecho = true;
      anotar("estado", { oro: $gameParty.gold(), pociones: $gameParty.numItems($dataItems[1]), amistad: $gameVariables.value(1), objeto: $dataItems[1].name });
      if (!DataManager.isThisGameFile(1)) { $gameSystem.onBeforeSave(); anotar("guardada", DataManager.saveGame(1)); }
      if (window.REX_MENU) try { REX_MENU.abrir(); anotar("menu", !!document.getElementById("rexm")); REX_MENU.cerrar(); } catch (e) { anotar("error", "menú: " + e.message); }
      anotar("listo", true);
    }
  };
})();
