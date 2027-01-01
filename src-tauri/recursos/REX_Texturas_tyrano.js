//=============================================================================
// REX · Copyright (C) 2026 CAZU · GPL-3.0-or-later
// Texturas mejoradas para TyranoScript. Cada imagen grande (rex_hd/) ocupa en la pantalla lo
// mismo que la original. No toca las imágenes del juego: quitar este archivo y su línea de
// index.html lo deja como estaba. Lo que guarda el juego nunca nombra rex_hd.
// Regla de este archivo: ES5 (hay juegos con navegadores viejos).
//=============================================================================
(function () {
    'use strict';
    // "data/bgimage/room.jpg": ["data/bgimage/room.jpg.webp", ancho, alto]  (claves en minúsculas)
    var LISTA = /*REX_LISTA*/{}/*FIN*/;
    if (navigator.deviceMemory && navigator.deviceMemory <= 3) return;
    if (!window.MutationObserver) return;

    var apagado = false, enPausa = 0, enlace = document.createElement('a');
    function entera(u) { enlace.href = u; return enlace.href; }
    var base = entera('./');
    function info(u) {
        if (apagado || enPausa || !u) return null;
        var r = entera(u);
        if (r.indexOf(base) !== 0) return null;
        r = r.slice(base.length).split(/[?#]/)[0];
        try { r = decodeURIComponent(r); } catch (e) {}
        r = r.toLowerCase();
        return Object.prototype.hasOwnProperty.call(LISTA, r) ? LISTA[r] : null;
    }
    function ruta(v) { return 'rex_hd/' + v[0].split('/').map(encodeURIComponent).join('/'); }

    var poner = Element.prototype.setAttribute, quitar = Element.prototype.removeAttribute;
    // data-rex = "ancho x alto | src que puso el juego".
    function soltarImg(el) {
        if (!el.getAttribute('data-rex')) return;
        quitar.call(el, 'srcset');
        quitar.call(el, 'data-rex');
    }
    // Comprueba que ocupa lo de siempre; si la mejorada falta o el navegador no divide entre 2, fuera.
    function revisar(e) {
        var el = e.target, marca = el.getAttribute('data-rex');
        if (!marca) return;
        var w = Number(marca.split('x')[0]);
        if (e.type === 'load' && el.naturalWidth === w) return;
        if (e.type === 'load' && el.naturalWidth === 2 * w) { apagado = true; limpiar(document.documentElement); }
        soltarImg(el);
    }
    function img(el, src) {
        var v = info(src);
        if (!v) {
            // html2canvas copia en «src» la grande: la marca se queda para poder volver atrás.
            if (!/(^|\/)rex_hd\//.test(src || '')) soltarImg(el);
            return;
        }
        if (el.getAttribute('srcset') && !el.getAttribute('data-rex')) return; // el juego usa el suyo
        var nuevo = ruta(v) + ' 2x';
        if (el.getAttribute('srcset') === nuevo) return;
        if (!el.__rexOido) {
            el.__rexOido = true;
            el.addEventListener('load', revisar);
            el.addEventListener('error', revisar);
        }
        poner.call(el, 'data-rex', v[1] + 'x' + v[2] + '|' + src);
        poner.call(el, 'srcset', nuevo);
    }

    // Fondos puestos con estilo: la grande, con el tamaño de la original si nadie pide otro.
    function fondo(el) {
        var estilo = el.style;
        if (!estilo) return;
        var bg = estilo.backgroundImage, mio = el.getAttribute('data-rex-bg');
        if (mio) {
            mio = JSON.parse(mio);
            if (bg.indexOf(mio[0]) >= 0) return;
            // El juego cambió el fondo: nuestro tamaño ya no vale.
            if (mio[2] && estilo.backgroundSize === mio[2]) estilo.backgroundSize = '';
            quitar.call(el, 'data-rex-bg');
        }
        var m = /^url\((['"]?)([^'"]*)\1\)$/.exec(bg || '');
        var v = m && info(m[2]);
        if (!v || !document.documentElement.contains(el)) return;
        var medida = '';
        if (!estilo.backgroundSize) {
            var c = window.getComputedStyle(el).backgroundSize;
            if (c === 'auto' || c === 'auto auto') {
                estilo.backgroundSize = v[1] + 'px ' + v[2] + 'px';
                medida = estilo.backgroundSize;
            }
        }
        poner.call(el, 'data-rex-bg', JSON.stringify([ruta(v), m[2], medida]));
        estilo.backgroundImage = 'url("' + ruta(v) + '")';
    }

    function mirar(el) {
        if (el.tagName === 'IMG') img(el, el.getAttribute('src'));
        fondo(el);
    }
    function conTodos(raiz, f) {
        if (!raiz || raiz.nodeType !== 1) return;
        f(raiz);
        var todos = raiz.querySelectorAll('img,[style],[data-rex],[data-rex-bg]');
        for (var i = 0; i < todos.length; i++) f(todos[i]);
    }
    // Deja el elemento como lo puso el juego (para guardar partidas y sacar sus fotos).
    function limpiar(raiz) {
        var cambiadas = [];
        conTodos(raiz, function (el) {
            var marca = el.getAttribute('data-rex');
            // La copia de html2canvas trae la grande en «src»: vuelve a la del juego.
            if (marca && /(^|\/)rex_hd\//.test(el.getAttribute('src') || '')) {
                poner.call(el, 'src', marca.slice(marca.indexOf('|') + 1));
                cambiadas.push(el);
            }
            soltarImg(el);
            var mio = el.getAttribute('data-rex-bg');
            if (!mio) return;
            mio = JSON.parse(mio);
            if (mio[2] && el.style.backgroundSize === mio[2]) el.style.backgroundSize = '';
            el.style.backgroundImage = 'url("' + mio[1] + '")';
            quitar.call(el, 'data-rex-bg');
        });
        return cambiadas;
    }
    // Tras cambiar «src», «currentSrc» tarda un momento: se espera (2 s como mucho).
    function cargada(el) {
        return new Promise(function (listo) {
            var vueltas = 0;
            (function ver() {
                if (++vueltas > 100 || (el.complete && el.currentSrc === el.src)) return listo();
                setTimeout(ver, 20);
            })();
        });
    }

    // Antes de pedir la imagen: así no se carga dos veces.
    var d = Object.getOwnPropertyDescriptor(HTMLImageElement.prototype, 'src');
    if (d && d.configurable && d.set) {
        Object.defineProperty(HTMLImageElement.prototype, 'src', {
            configurable: true, enumerable: d.enumerable, get: d.get,
            set: function (x) { img(this, String(x)); d.set.call(this, x); }
        });
    }
    Element.prototype.setAttribute = function (n, x) {
        if (this.tagName === 'IMG' && String(n).toLowerCase() === 'src') img(this, String(x));
        return poner.apply(this, arguments);
    };

    new MutationObserver(function (cambios) {
        for (var i = 0; i < cambios.length; i++) {
            var c = cambios[i];
            if (c.type === 'attributes') mirar(c.target);
            else for (var k = 0; k < c.addedNodes.length; k++) conTodos(c.addedNodes[k], mirar);
        }
    }).observe(document.documentElement, { subtree: true, childList: true, attributes: true, attributeFilter: ['src', 'style'] });
    conTodos(document.documentElement, mirar);

    // Las partidas guardan el HTML de las capas con outerHTML de TyranoScript: sin rastro de REX.
    var jq = window.jQuery;
    if (jq && jq.fn.outerHTML) {
        var deAntes = jq.fn.outerHTML;
        jq.fn.outerHTML = function (s) {
            if (s || !this[0] || this[0].nodeType !== 1) return deAntes.apply(this, arguments);
            var copia = this[0].cloneNode(true);
            limpiar(copia);
            return deAntes.call(jq(copia));
        };
    }
    // La foto de la partida se hace con las originales (html2canvas no entiende «2x»). Mientras la
    // hace no se cambia ninguna imagen: él mismo las vuelve a pedir y las quiere como las del juego.
    var foto = window.html2canvas;
    if (foto) {
        window.html2canvas = function (el, op) {
            var o = {}, k;
            for (k in op) o[k] = op[k];
            var otra = o.onclone;
            o.onclone = function (doc) {
                var yo = this, args = arguments, esperan = limpiar(doc.documentElement).map(cargada);
                return Promise.all(esperan).then(function () { return otra && otra.apply(yo, args); });
            };
            enPausa++;
            var fin = function () { if (!--enPausa) conTodos(document.documentElement, mirar); };
            var hecha = foto.call(this, el, o);
            hecha.then(fin, fin);
            return hecha;
        };
    }
})();
