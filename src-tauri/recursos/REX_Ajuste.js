//=============================================================================
// REX_Ajuste.js - CAZU
//=============================================================================
/*:
 * @target MZ MV
 * @plugindesc REX: el texto traducido cabe en el cuadro (parte renglones y achica la letra si hace falta).
 * @author CAZU
 * @help
 * Lo pone REX al aplicar una traducción y lo quita al deshacerla.
 * - Mensajes: mide cada renglón con la letra real del juego y lo parte antes de
 *   que se salga por la derecha. Si pasan de 4 renglones, el juego abre otra caja.
 * - Ventana de ayuda (descripciones): parte y, si aun así no cabe, achica la letra.
 */
(function () {
  'use strict';
  // Códigos ya convertidos (\x1bC[2], \x1b{, \x1bI[5]...): no ocupan sitio, salvo los iconos.
  var CODIGO = /\x1b(?:[A-Za-z]+(?:\[[^\]]*\])?|[{}$.|!<>^])/g;
  var ICONO = /\x1bI\[\d+\]/gi;

  function anchoIcono() {
    if (typeof ImageManager !== 'undefined' && ImageManager.iconWidth) return ImageManager.iconWidth + 4;
    return 36;
  }

  function medir(win, t) {
    var iconos = (t.match(ICONO) || []).length;
    return win.textWidth(t.replace(CODIGO, '')) + iconos * anchoIcono();
  }

  function envolver(win, texto, ancho) {
    return texto.split('\n').map(function (linea) {
      if (medir(win, linea) <= ancho) return linea;
      var out = [];
      var actual = '';
      linea.split(' ').forEach(function (p) {
        var prueba = actual ? actual + ' ' + p : p;
        if (actual && medir(win, prueba) > ancho) {
          out.push(actual);
          actual = p;
        } else {
          actual = prueba;
        }
      });
      out.push(actual);
      return out.join('\n');
    }).join('\n');
  }

  function relleno(win) {
    if (typeof win.itemPadding === 'function') return win.itemPadding();
    if (typeof win.textPadding === 'function') return win.textPadding();
    return 6;
  }

  var convertir = Window_Base.prototype.convertEscapeCharacters;
  Window_Base.prototype.convertEscapeCharacters = function (text) {
    var t = convertir.apply(this, arguments);
    var mensaje = this instanceof Window_Message;
    var ayuda = this instanceof Window_Help;
    var rollo = typeof Window_ScrollText !== 'undefined' && this instanceof Window_ScrollText;
    if (!(mensaje || ayuda || rollo) || this._rexMidiendo || !this.contents || typeof t !== 'string') return t;
    try {
      this._rexMidiendo = true;
      this._rexLetra = 0;
      this.resetFontSettings();
      var x0 = mensaje ? (typeof this.newLineX === 'function' ? this.newLineX({}) : 0) + 4 : relleno(this) * 2;
      var ancho = this.contentsWidth() - x0;
      if (ancho < 100) return t;
      var r = envolver(this, t, ancho);
      if (ayuda) {
        var base = this.contents.fontSize;
        var hueco = Math.max(4, this.lineHeight() - base);
        var alto = typeof this.contentsHeight === 'function' ? this.contentsHeight() : this.contents.height;
        var tam = base;
        while (r.split('\n').length * (tam + hueco) > alto && tam - 2 >= base * 0.6) {
          tam -= 2;
          this.contents.fontSize = tam;
          r = envolver(this, t, ancho);
        }
        if (tam !== base) this._rexLetra = tam;
      }
      return r;
    } catch (e) {
      return t;
    } finally {
      this._rexMidiendo = false;
    }
  };

  // La letra achicada se mantiene mientras se dibuja esa descripción.
  var reiniciar = Window_Base.prototype.resetFontSettings;
  Window_Base.prototype.resetFontSettings = function () {
    reiniciar.apply(this, arguments);
    if (this._rexLetra && this.contents) this.contents.fontSize = this._rexLetra;
  };
})();
