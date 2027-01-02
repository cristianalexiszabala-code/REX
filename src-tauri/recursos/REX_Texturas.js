//=============================================================================
// REX · Copyright (C) 2026 CAZU · GPL-3.0-or-later
// Texturas mejoradas para RPG Maker MV y MZ. El juego sigue creyendo que cada
// imagen mide lo de siempre; solo cambia lo que recibe la gráfica (rex_hd/).
// No toca las imágenes originales: quitarlo deja el juego como estaba.
// Regla de este archivo: ES5 (los juegos de MV traen un Chromium viejo).
//=============================================================================
/*:
 * @plugindesc REX: texturas mejoradas
 * @author CAZU
 */
(function() {
    'use strict';
    if (typeof PIXI === 'undefined' || typeof Bitmap === 'undefined' || typeof Graphics === 'undefined') return;

    var LISTA = /*REX_LISTA*/{}/*FIN*/;   // "img/characters/actor1.png": 1 (en minúsculas)
    var ESC = 2, BASE = 'rex_hd/';
    var V4 = /^4\./.test(PIXI.VERSION), V5 = /^5\./.test(PIXI.VERSION);
    if (!V4 && !V5) return;

    // --- El lienzo, al doble solo si la pantalla lo aprovecha -------------------
    // En un equipo flojo, o con una pantalla casi del tamaño del juego, no se hace nada.
    var R = ESC;
    if (navigator.deviceMemory && navigator.deviceMemory <= 3) return;
    try {
        var dpr = window.devicePixelRatio || 1, cfg = window.$dataSystem && window.$dataSystem.advanced;
        var alto = (cfg && cfg.screenHeight) || (window.SceneManager && SceneManager._screenHeight) || 624;
        if (screen.height * dpr <= alto * 1.2) return;
    } catch (e) {}

    function alDoble(obj, nombre) {
        var antes = obj && obj[nombre];
        if (!antes) return;
        obj[nombre] = function() {
            var r = PIXI.settings.RESOLUTION;
            PIXI.settings.RESOLUTION = R;
            try { return antes.apply(this, arguments); } finally { PIXI.settings.RESOLUTION = r; }
        };
    }
    if (R > 1) {
        alDoble(Graphics, V4 ? '_createRenderer' : '_createPixiApp');
        var lienzo = Graphics._updateCanvas;
        // El tamaño en pantalla lo calcula el juego con la medida de siempre; después crece por dentro.
        Graphics._updateCanvas = function() {
            lienzo.apply(this, arguments);
            var r = this._renderer || (this._app && this._app.renderer);
            if (r && r.resolution === R) {
                this._canvas.width = this._width * R;
                this._canvas.height = this._height * R;
            }
        };
        // Los filtros (tono de la pantalla, ventanas) pintan en una hoja aparte: también al doble.
        var filtros = V4 ? PIXI.FilterManager || (PIXI.WebGLRenderer && PIXI.WebGLRenderer.__plugins && null) : PIXI.systems && PIXI.systems.FilterSystem;
        var subir = function(f) { for (var i = 0; f && i < f.length; i++) if (f[i] && f[i].resolution === 1) f[i].resolution = R; };
        if (V5 && filtros) {
            var push5 = filtros.prototype.push;
            filtros.prototype.push = function(o, f) { subir(f); return push5.apply(this, arguments); };
        } else if (V4) {
            var crear = Graphics._createRenderer;
            Graphics._createRenderer = function() {
                crear.apply(this, arguments);
                var fm = this._renderer && this._renderer.filterManager;
                if (!fm) return;
                var push4 = fm.pushFilter;
                fm.pushFilter = function(o, f) { subir(f); return push4.apply(this, arguments); };
            };
        }
    }

    // --- Imágenes ---------------------------------------------------------------
    function clave(url) {
        var u = String(url || '').split('?')[0].replace(/\\/g, '/').replace(/^\.\//, '');
        try { u = decodeURIComponent(u); } catch (e) {}
        u = u.toLowerCase().replace(/\.(rpgmvp|png_)$/, '.png');
        return LISTA.hasOwnProperty(u) ? u : null;
    }
    function ruta(k) { return BASE + String(LISTA[k]).split('/').map(encodeURIComponent).join('/'); }

    var cambios = 0;
    function cambiar(bt, img) {
        // Mismo ancho y alto para el juego; por dentro, el doble de puntos.
        if (V4) {
            bt.source = img;
            bt.resolution = ESC;
            bt.update();
        } else {
            var w = bt.width, h = bt.height;
            if (bt.resource) { bt.resource.unbind(bt); bt.resource = null; }
            bt.resolution = ESC;
            bt.setResource(new PIXI.resources.ImageResource(img, { createBitmap: false }));
            if (bt.width !== w || bt.height !== h) bt.setSize(w, h, ESC);
            bt.update();
        }
        bt._rexHd = img;
        cambios++;
    }

    var crearBase = Bitmap.prototype._createBaseTexture;
    Bitmap.prototype._createBaseTexture = function(source) {
        crearBase.apply(this, arguments);
        if (source !== this._image || !source || !this._url) return;  // lienzos del juego: como siempre
        var k = clave(this._url);
        if (!k) return;
        // El juego puede pedir la textura antes de que su imagen termine de llegar: se mide al final.
        var bt = this.__baseTexture || this._baseTexture, img = new Image(), faltan = 2;
        var listo = function() {
            if (--faltan || bt._destroyed) return;
            if (img.width !== source.width * ESC || img.height !== source.height * ESC) return;
            try { if (V5) source._rexHd = img; cambiar(bt, img); } catch (e) { console.warn('[REX] textura', k, e); }
        };
        img.onload = listo;
        if (source.complete && source.width) faltan = 1;
        else source.addEventListener('load', listo);
        img.src = ruta(k);
    };

    // --- Mapa: las casillas se copian a una hoja grande; aquí esa hoja mide el doble --
    function alTamano(s, hd) {
        if (hd) return hd;
        var c = document.createElement('canvas');
        c.width = s.width * ESC; c.height = s.height * ESC;
        var x = c.getContext('2d');
        x.imageSmoothingEnabled = false;
        x.drawImage(s, 0, 0, c.width, c.height);
        return c;
    }
    function cabe4096() {
        var g = document.createElement('canvas').getContext('webgl');
        return !!g && g.getParameter(g.MAX_TEXTURE_SIZE) >= 4096;
    }
    var TR = V4 && PIXI.tilemap && PIXI.tilemap.TileRenderer;
    if (R > 1 && TR && TR.prototype.initBounds && TR.prototype.bindTextures) {
        var hoja = function(f) {
            return function() {
                var antes = PIXI.RenderTexture.create;
                PIXI.RenderTexture.create = function(w, h, m) { return antes.call(PIXI.RenderTexture, w, h, m, ESC); };
                try { return f.apply(this, arguments); } finally { PIXI.RenderTexture.create = antes; }
            };
        };
        if (cabe4096()) {
            TR.prototype.initBounds = hoja(TR.prototype.initBounds);
            TR.prototype.bindTextures = function(renderer, shader, textures) {
                var i, gl = renderer.gl, n = this.maxTextures;
                if (textures.length > 4 * n) return;
                for (i = 0; i < textures.length; i++) {
                    var t = textures[i], hueco = this.boundSprites[i >> 2][i & 3];
                    if (!t || !t.valid) continue;
                    var bt = t.baseTexture, sello = bt._rexHd || bt.source;
                    if (hueco._rexBt === bt && hueco._rexSello === sello) continue;
                    hueco._rexBt = bt; hueco._rexSello = sello; hueco.texture = t;
                    var g = this.glTextures[i >> 2];
                    renderer.bindTexture(g, 0, true);
                    var x = g.baseTexture._glTextures[renderer.CONTEXT_UID];
                    gl.pixelStorei(gl.UNPACK_PREMULTIPLY_ALPHA_WEBGL, 1);
                    gl.texSubImage2D(gl.TEXTURE_2D, 0, hueco.position.x * ESC, hueco.position.y * ESC, x.format, x.type, alTamano(bt.source, bt._rexHd));
                }
                this.texLoc.length = 0;
                for (i = 0; i < n; i++) this.texLoc.push(renderer.bindTexture(this.glTextures[i], i, true));
                shader.uniforms.uSamplers = this.texLoc;
            };
        }
    }

    // MZ trae su propio dibujante del mapa: tres hojas de 2048 con las casillas.
    var TZ = V5 && window.Tilemap && Tilemap.Renderer, CZ = V5 && window.Tilemap && Tilemap.Layer;
    if (R > 1 && TZ && CZ && TZ.prototype.updateTextures && CZ.prototype.render && cabe4096()) {
        var copiar = TZ.prototype.updateTextures, pintar = CZ.prototype.render, roto = false;
        TZ.prototype.updateTextures = function(renderer, images) {
            var hojas = this._internalTextures, i, t;
            if (roto || !hojas || !hojas.length) return copiar.apply(this, arguments);
            try {
                var gl = renderer.gl;
                for (i = 0; i < hojas.length; i++) {
                    t = hojas[i];
                    if (t.resolution !== 1 || t.width !== 2048) continue;
                    t.setSize(2048, 2048, ESC);
                    if (t.framebuffer) t.framebuffer.resize(2048 * ESC, 2048 * ESC);
                }
                for (i = 0; i < images.length; i++) {
                    if (!images[i] || !images[i].width) continue;
                    renderer.texture.bind(hojas[i >> 2], 0);
                    gl.pixelStorei(gl.UNPACK_PREMULTIPLY_ALPHA_WEBGL, 1);
                    gl.texSubImage2D(gl.TEXTURE_2D, 0, 1024 * ESC * (i % 2), 1024 * ESC * ((i >> 1) % 2), gl.RGBA, gl.UNSIGNED_BYTE, alTamano(images[i], images[i]._rexHd));
                }
                // La gráfica no lanza errores: hay que preguntarle.
                if (gl.getError()) throw new Error('la hoja no creció');
            } catch (e) {
                // Un motor distinto al que se conoce: el mapa se queda como siempre.
                roto = true;
                console.warn('[REX] mapa', e);
                for (i = 0; i < hojas.length; i++) {
                    t = hojas[i];
                    t.setSize(2048, 2048, 1);
                    if (t.framebuffer) t.framebuffer.resize(2048, 2048);
                }
                copiar.apply(this, arguments);
            }
        };
        // Una textura mejorada que llega con el mapa ya en pantalla.
        CZ.prototype.render = function() {
            if (this._rexCambios !== cambios) { this._rexCambios = cambios; this._needsTexturesUpdate = true; }
            return pintar.apply(this, arguments);
        };
    }
})();
