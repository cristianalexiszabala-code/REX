# REX · Copyright (C) 2026 CAZU · GPL-3.0-or-later.
# Texturas mejoradas: cuando el juego se ve más grande que su tamaño original, usa la copia
# grande de cada imagen (game/rex_hd/) en su mismo sitio y tamaño. No toca los originales:
# borrar este archivo (y su .rpyc) y la carpeta rex_hd deja el juego como estaba.
# Vale desde Ren'Py 6.99 hasta 8: si algo no existe en esa versión, el juego sigue igual.
init -1800 python:
    def _rex_hd_poner():
        import renpy.display.im as im
        from renpy.display.matrix import Matrix2D
        ESC = 2.0
        PRE = "rex_hd/"
        hay = {}
        for f in renpy.list_files():
            if f.startswith(PRE):
                hay[f[len(PRE):].rpartition(".")[0].lower()] = f
        if not hay:
            return
        hechas = {}

        def grande(self):
            # None = esta imagen va como siempre.
            if type(self) is not im.Image:
                return None
            d = renpy.display.draw
            if d is None or getattr(d, "draw_per_virt", 1.0) <= 1.01:
                return None
            n = self.filename
            if n in hechas:
                return hechas[n]
            r = None
            k = n.replace("\\", "/").lower()
            f = hay.get(k) or hay.get("images/" + k)
            if f:
                r = im.Image(f)
            hechas[n] = r
            return r

        pintar = im.ImageBase.render
        prever = im.ImageBase.predict_one

        def render(self, w, h, st, at):
            try:
                g = grande(self)
                if g is not None:
                    c = pintar(g, w, h, st, at)
                    rv = renpy.display.render.Render(c.width / ESC, c.height / ESC)
                    rv.forward = Matrix2D(ESC, 0, 0, ESC)
                    rv.reverse = Matrix2D(1 / ESC, 0, 0, 1 / ESC)
                    rv.blit(c, (0, 0))
                    return rv
            except Exception:
                hechas[getattr(self, "filename", None)] = None
            return pintar(self, w, h, st, at)

        def predict_one(self):
            try:
                g = grande(self)
            except Exception:
                g = None
            return prever(g or self)

        im.Image.render = render
        im.Image.predict_one = predict_one

        # Las grandes ocupan 4 veces más: más sitio para no releerlas del disco a cada rato.
        mb = getattr(config, "image_cache_size_mb", None)
        if mb:
            config.image_cache_size_mb = max(mb, min(mb * 2, 900))
        elif getattr(config, "image_cache_size", None):
            config.image_cache_size = config.image_cache_size * 3

    try:
        _rex_hd_poner()
    except Exception:
        pass
