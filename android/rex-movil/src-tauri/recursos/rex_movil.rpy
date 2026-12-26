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

    # Con cada frase nueva se volvía a escribir y firmar el archivo de lo ya leído (persistent): ahora cada 15 s.
    # Al salir o irse al fondo lo guarda rex-renpy.js.
    escrito = {"t": 0}
    try:
        pe = renpy.persistent

        def toca(force=False):
            if not force and time.time() - escrito["t"] < 15:
                return False
            escrito["t"] = time.time()
            return True

        if hasattr(pe, "update_task"):
            tarea = pe.update_task

            def update_task(force_save=False, **k):
                return tarea(force_save, **k) if toca(force_save or not k.get("background", True)) else iter(())

            pe.update_task = update_task
        else:
            actualizar = pe.update

            def update(force_save=False):
                if toca(force_save):
                    actualizar(force_save)

            pe.update = update
    except Exception:
        pass

    imagenes = renpy.display.im.cache

    # Imágenes: el motor las abría en el mismo hilo del juego (medio segundo parado por cada fondo) y mientras tanto
    # ponía un cuadro gris. Ahora el navegador las abre aparte (REX_IMG en rex-renpy.js) y aquí solo se copian.
    esperan = {}  # imagen -> [archivos, interacción en que se pidió]
    leidas = {"n": 0}
    propias = {"t": -1, "l": set()}
    try:
        import json
        correr = emscripten.run_script_int
        correr("REX_IMG.n")
        Imagen = renpy.display.im.Image
        abrir = Imagen.load
        precargar = imagenes.preload_texture
        faltaba = w.DownloadNeeded

        def en_js(orden, rel, *resto):
            return correr("REX_IMG.%s(%s)" % (orden, ",".join([json.dumps(rel)] + [str(int(x)) for x in resto])))

        def remoto(nombre):
            # La dirección para pedirla, o None si el motor ya la tiene (o no existe: que lo diga él).
            try:
                renpy.loader.load(nombre, directory="images").close()
            except faltaba as e:
                return e.relpath
            except Exception:
                pass
            return None

        def cargar(self, *a, **k):
            rel = None if self.is_svg else remoto(self.filename)
            if rel is None:
                return abrir(self, *a, **k)
            if en_js("estado", rel) == 2:
                t = en_js("talla", rel)
                s = renpy.display.pgrender.surface_unscaled((t >> 15, t & 32767), True)
                if en_js("tomar", rel, s._pixels_address, s.get_pitch()):
                    return s
            # Nadie la pidió antes: se trae ya mismo, sin el cuadro gris.
            f = os.path.join(c.gamedir, rel)
            if en_js("traer", rel):
                w.to_unlink[f] = time.time()
            return abrir(self, *a, **k)

        def pedidos(im):
            return [r for r in [remoto(f) for f in im.predict_files() if not f.lower().endswith(".svg")] if r]

        def precarga(im, l=None):
            l = l or pedidos(im)
            if [r for r in l if en_js("pedir", r) < 2]:
                esperan[im] = [l, imagenes.time]
            else:
                precargar(im)

        def adelantar():
            # El motor solo precarga con la pantalla quieta, y la flechita que parpadea al final del texto (Ren'Py 7)
            # nunca la deja quieta: las que hay que traer se piden desde aquí, que no frena nada. Una por cuadro.
            if propias["t"] != imagenes.time:
                propias["t"] = imagenes.time
                propias["l"] = set()
            for im in list(imagenes.preloads):
                if im in propias["l"] or im in imagenes.preload_blacklist:
                    continue
                try:
                    l = pedidos(im)
                    if l:
                        imagenes.preloads.remove(im)
                        precarga(im, l)
                        return
                except Exception:
                    pass
                propias["l"].add(im)

        def recibir():
            n = correr("REX_IMG.n")
            if n == leidas["n"]:
                return
            for im, (l, t) in sorted(esperan.items(), key=lambda x: -x[1][1]):
                e = [en_js("estado", r) for r in l]
                if 1 in e:
                    continue
                del esperan[im]
                if 0 in e or t < imagenes.time - 3:
                    continue # ya no hace falta
                if imagenes.cleanout():
                    try:
                        precargar(im)
                        renpy.display.draw.ready_one_texture()
                    except Exception:
                        pass
                return # una por cuadro
            leidas["n"] = n

        Imagen.load = cargar
        imagenes.preload_texture = precarga
    except Exception:
        adelantar = None

    def procesar():
        if sueltas:
            soltar_imagenes()
        if adelantar:
            if imagenes.preloads:
                adelantar()
            if esperan:
                recibir()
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
