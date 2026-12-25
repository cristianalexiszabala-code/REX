# REX en el teléfono: menos memoria y partidas a salvo. Lo agrega REX a game.zip; no toca el juego.
# Firmado: CAZU
init 1900 python hide:
    import os, time, renpy # aquí renpy es el motor entero, no renpy.exports
    try:
        import emscripten
        mb = emscripten.run_script_int("window.REX_MB || 128")
    except Exception:
        mb = 128

    c = renpy.config

    # Imágenes ya dibujadas que se guardan. Nunca más de lo que pide el juego.
    try:
        pantalla = max(1, c.screen_width * c.screen_height * 4 * 2)
        if c.image_cache_size is not None:
            mb = min(mb, c.image_cache_size * pantalla // 1048576)
        elif c.image_cache_size_mb:
            mb = min(mb, c.image_cache_size_mb)
        c.image_cache_size = None
        c.image_cache_size_mb = max(32, mb)
    except Exception:
        pass

    # Android puede cerrar la app en cualquier momento: partida automática más seguida.
    if c.autosave_frequency and c.autosave_frequency > 60:
        c.autosave_frequency = 60

    # Lo que baja el motor (imágenes, música) queda en memoria 1 o 2 minutos, o para siempre la música:
    # pasando texto rápido se juntan cientos de MB. Aquí se suelta antes; si vuelve a hacer falta, se pide otra vez.
    w = renpy.webloader
    original = w.process_downloaded_resources
    tope = 16 * 1048576 if mb <= 96 else 32 * 1048576
    visto = {}
    estado = {"antes": 0}

    # Ren'Py Web 7 no suelta NINGUNA imagen de la tarjeta gráfica: el motor confía en GLTexture.__del__ y en su
    # compilación para Python 2 ese método no existe. Con ~200 imágenes vistas Android cerraba el juego.
    sueltas = []
    try:
        g = renpy.gl2.gl2texture
        if not hasattr(g.GLTexture, "__del__"):
            import struct
            from renpy.uguu import uguu
            nacer = g.GLTexture.__init__

            def cargador():
                return getattr(renpy.display.draw, "texture_loader", None)

            def al_nacer(self, size, loader, generate=False):
                nacer(self, size, loader, generate)
                self.rex_cargador = loader

            def al_morir(self):
                try:
                    if self.loaded and self.number:
                        sueltas.append((self.rex_cargador, self.number))
                except Exception:
                    pass

            g.Texture.__init__ = al_nacer
            g.Texture.__del__ = al_morir
        else:
            cargador = None
    except Exception:
        cargador = None

    def soltar_imagenes():
        actual = cargador()
        # Si los gráficos se reiniciaron, los números viejos ya son de otras imágenes: no se tocan.
        n = [i for l, i in sueltas if l is actual]
        del sueltas[:]
        if n:
            uguu.glDeleteTextures(len(n), struct.pack("%dI" % len(n), *n))

    imagenes = renpy.display.im.cache

    def procesar():
        if sueltas:
            soltar_imagenes()
        musica = [r for r in w.queue if r.rtype == "music" and r.download_completed()] if w.queue else []
        original()
        ahora = time.time()
        for r in musica:
            w.to_unlink.setdefault(os.path.join(c.gamedir, r.relpath), ahora)
        if ahora - estado["antes"] < 1.0:
            return
        estado["antes"] = ahora
        # Pasando texto rápido no hay ratos libres, que es cuando el motor recorta las imágenes guardadas.
        if imagenes.get_total_size() > imagenes.cache_limit:
            imagenes.cleanout()
        if not w.to_unlink:
            return
        with w.queue_lock:
            for f in list(visto):
                if f not in w.to_unlink:
                    del visto[f]
            lista = []
            total = 0
            for f, v in list(w.to_unlink.items()):
                if visto.get(f, (None,))[0] != v:
                    try:
                        visto[f] = (v, ahora, os.path.getsize(f))
                    except Exception:
                        w.to_unlink.pop(f, None)
                        continue
                total += visto[f][2]
                lista.append((visto[f][1], f, visto[f][2]))
            lista.sort()
            for t, f, n in lista:
                if total <= tope or ahora - t < 5.0:
                    break
                try:
                    os.unlink(f)
                except Exception:
                    pass
                w.to_unlink.pop(f, None)
                visto.pop(f, None)
                total -= n

    w.process_downloaded_resources = procesar
