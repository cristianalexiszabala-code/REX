// REX en el teléfono · RPG Maker MV/MZ sin tirones en mapas grandes.
// Se activa cuando ya existe el motor y ANTES de los plugins del juego: si un plugin cambia lo mismo, manda el plugin.
// 1. Imágenes: se abren en otro hilo. Antes el juego se paraba entero la primera vez que dibujaba cada una.
// 2. Personajes y objetos lejos de la pantalla: no se dibujan y se actualizan menos seguido.
//    Lo que hacen (mover, eventos en paralelo) no cambia: eso vive en Game_Event y aquí no se toca.
//    Su imagen tampoco se carga hasta que el jugador se acerca: primero lo cercano y hacia donde camina.
// 3. MV: tras un tirón repetía hasta 15 pasos de golpe y cada cuadro salía más lento que el anterior.
// Firmado: CAZU
(() => {
  "use strict";
  const pintor = () => (Graphics._app && Graphics._app.renderer) || Graphics._renderer; // MZ | MV
  const RAM = navigator.deviceMemory || 4;

  /* ---------- 1. imágenes ---------- */
  const DEL_MAPA = /img\/(characters|tilesets|parallaxes)\//;
  const listas = new Map(); // <img> -> ImageBitmap ya abierto, a la espera de pasar a la gráfica
  const TOPE = (RAM >= 6 ? 32 : 16) * 1e6; // píxeles en espera (4 bytes cada uno)
  let enEspera = 0;
  const soltar = img => { const b = listas.get(img); if (b) { listas.delete(img); enEspera -= b.width * b.height; } return b; };
  [window.WebGLRenderingContext, window.WebGL2RenderingContext].forEach(C => C && ["texImage2D", "texSubImage2D"].forEach(n => {
    const o = C.prototype[n];
    C.prototype[n] = function () {
      const u = arguments.length - 1, b = listas.size && soltar(arguments[u]);
      if (!b) return o.apply(this, arguments);
      // Las imágenes abiertas ya van multiplicadas por su transparencia: solo valen si el motor lo pide así.
      if (this.getParameter(this.UNPACK_PREMULTIPLY_ALPHA_WEBGL)) arguments[u] = b;
      try { return o.apply(this, arguments); } finally { b.close(); }
    };
  }));
  const porSubir = [];
  const alCargar = Bitmap.prototype._onLoad;
  // Abre la imagen de `mapa` en otro hilo y avisa (siempre, y una sola vez) con `fin`. Devuelve false si no conviene:
  // las chicas se abren en un momento; pasado el tope de memoria, como siempre.
  const abrir = (mapa, origen, fin, turno) => {
    const img = mapa._image, px = img ? img.width * img.height : 0;
    // Las del mapa pasan pronto a la gráfica: si no hay sitio, esperan su turno en vez de abrirse aquí y parar el juego.
    if (px >= 150000 && px < TOPE && enEspera + px > TOPE && DEL_MAPA.test(mapa._url || "") && pintor() && pintor().gl && (turno = turno || 0) < 60) {
      setTimeout(() => { if (mapa._image === img && !abrir(mapa, origen, fin, turno + 1)) fin(false); }, 50);
      return true;
    }
    if (px < 150000 || enEspera + px > TOPE || !pintor() || !pintor().gl) return false;
    enEspera += px;
    let hecho = false;
    const seguir = b => {
      if (hecho) { if (b) b.close(); return; }
      hecho = true; clearTimeout(reloj);
      // El juego la soltó (cambió de mapa) o ya no es la misma: no se guarda nada.
      if (b && mapa._image === img && !listas.has(img) && b.width * b.height === px) listas.set(img, b); else { enEspera -= px; if (b) b.close(); }
      if (mapa._image === img) fin(listas.has(img));
    };
    const reloj = setTimeout(seguir, 3000); // si algo se atasca, el juego sigue como siempre
    origen().then(b => createImageBitmap(b, { premultiplyAlpha: "premultiply" })).then(seguir, () => seguir());
    return true;
  };
  // Los MV viejos pasan todo por un lienzo: ahí abrirlas aparte no sirve de nada.
  const MV = !!window.Decrypter, ENOTRO = !!(window.createImageBitmap && window.fetch && typeof alCargar === "function" && Bitmap.prototype._createBaseTexture);
  if (ENOTRO) Bitmap.prototype._onLoad = function () {
    const img = this._image, src = img && img.src, archivo = () => fetch(src).then(r => r.blob());
    const va = img && abrir(this, archivo, lista => {
      alCargar.call(this);
      if (lista && DEL_MAPA.test(this._url || "")) porSubir.push(this);
    });
    if (!va) alCargar.apply(this, arguments);
  };
  // Vuelve a abrir una que la gráfica ya soltó por llevar un minuto lejos (también si el archivo viene cifrado:
  // el <img> la conserva sin abrir, y dibujarla en un lienzo aparte sería abrirla aquí mismo).
  const abriendo = new Map(); // las que se están abriendo otra vez, con su <img>
  const reabrir = b => {
    if (!b._image || abriendo.get(b) === b._image || listas.has(b._image) || !b.isReady()) return; // sin cargar todavía: ya la abre _onLoad
    const url = b._url || "", cifrada = window.Decrypter ? Decrypter.hasEncryptedImages && !Decrypter.checkImgIgnore(url) : !!(window.Utils && Utils.hasEncryptedImages && Utils.hasEncryptedImages());
    const origen = () => !cifrada ? fetch(url).then(r => r.blob())
      : fetch(window.Decrypter ? Decrypter.extToEncryptExt(url) : url + "_").then(r => r.arrayBuffer()).then(a => new Blob([window.Decrypter ? Decrypter.decryptArrayBuffer(a) : Utils.decryptArrayBuffer(a)]));
    if (abrir(b, origen, lista => { abriendo.delete(b); if (lista) porSubir.push(b); })) abriendo.set(b, b._image);
  };
  // Las del mapa pasan a la gráfica antes de que hagan falta, una por cuadro (mientras carga el mapa, de a cuatro).
  const subir = () => {
    let k = 0;
    if (porSubir.length > 1) { // primero la del personaje más cercano; las que no son de personajes (mapa, fondo), antes que todas
      const e = SceneManager._scene && SceneManager._scene._spriteset, d = new Map();
      ((e && e._characterSprites) || []).forEach(s => { if (s._bitmap && s._character) d.set(s._bitmap, Math.min(distancia(s), d.has(s._bitmap) ? d.get(s._bitmap) : 1e9)); });
      let menor = 1e9;
      porSubir.forEach((b, i) => { const x = /characters\//.test(b._url || "") ? (d.has(b) ? d.get(b) : 1e8) : -1; if (x < menor) { menor = x; k = i; } });
    }
    const b = porSubir.splice(k, 1)[0], t = b && (b._baseTexture || b.__baseTexture), r = pintor();
    if (!t || !listas.has(b._image) || !r) return;
    if (b.checkDirty) b.checkDirty(); // MV la subía otra vez al dibujarla
    try { if (r.texture && r.texture.bind) r.texture.bind(t, 0); else if (r.bindTexture) r.bindTexture(t); } catch (e) { /* se subirá al dibujarla */ }
    if (listas.has(b._image)) { soltar(b._image).close(); } // ya estaba en la gráfica: que no ocupe sitio en la espera
  };
  // Fotos y fondos que se cargaron y nadie dibujó en un minuto: se suelta su memoria (el juego las abre como siempre).
  let vistas = new Set();
  setInterval(() => { vistas.forEach(i => { const b = soltar(i); if (b) b.close(); }); vistas = new Set(listas.keys()); }, 30000);
  // MV olvida imágenes que el mapa todavía usa y las vuelve a cargar: la misma quedaba dos veces en la memoria.
  const normal = ImageManager.loadNormalBitmap, delMapa = new Map();
  let mapaDe = null;
  if (ImageManager._imageCache && ImageManager._generateCacheKey && typeof normal === "function") ImageManager.loadNormalBitmap = function (ruta, tono) {
    if (!/^img\/characters\//.test(ruta)) return normal.apply(this, arguments);
    if (mapaDe !== $dataMap) { mapaDe = $dataMap; delMapa.clear(); }
    const k = this._generateCacheKey(ruta, tono), b = delMapa.get(k);
    if (b && b.isReady() && !this._imageCache.get(k)) this._imageCache.add(k, b);
    const r = normal.apply(this, arguments);
    delMapa.set(k, r);
    return r;
  };
  // MZ tira todas las imágenes al cambiar de mapa, también las que usa el siguiente. Las del mapa se guardan sin
  // abrirlas otra vez: volver a un sitio reciente no carga nada. El tope de abajo decide cuáles se quedan.
  const guardadas = new Map(), limpiar = ImageManager.clear, desdeUrl = ImageManager.loadBitmapFromUrl;
  const enGrafica = b => { const r = pintor(), t = b._baseTexture; return !!(t && t._glTextures && r && t._glTextures[r.CONTEXT_UID]); };
  if (!MV && ENOTRO && ImageManager._cache && typeof limpiar === "function" && typeof desdeUrl === "function") {
    ImageManager.clear = function () {
      const c = this._cache;
      for (const u in c) {
        const b = c[u];
        // Solo si está entera, en la gráfica y nadie dibujó encima (un plugin puede pintar sobre ella).
        if (DEL_MAPA.test(u) && !guardadas.has(u) && b.isReady() && !b.isError() && !b._canvas && enGrafica(b)) { guardadas.set(u, b); delete c[u]; }
      }
      return limpiar.apply(this, arguments);
    };
    ImageManager.loadBitmapFromUrl = function (u) {
      const b = guardadas.get(u);
      if (b) { guardadas.delete(u); if (!this._cache[u] && b._baseTexture && enGrafica(b) && !b._canvas) this._cache[u] = b; else if (this._cache[u] !== b) b.destroy(); }
      return desdeUrl.apply(this, arguments);
    };
  }
  // Tope de memoria de imágenes: mientras quepan, se quedan (volver atrás no cuesta nada); al pasarse, se sueltan
  // primero las que llevan más tiempo sin usarse. Antes se borraba todo lo que llevara un minuto sin verse.
  // El tope sale de la RAM libre del celular: la mitad de lo que sobre después de dejarle 600 MB a Android.
  let tope = RAM <= 2 ? 128 : RAM >= 6 ? 320 : 224, peso = 0, fijo = false;
  const conCache = window.ImageCache && ImageCache.limit === 10 * 1000 * 1000; // MV: su caché (en píxeles) sigue al tope
  const ponerTope = mb => { tope = Math.round(Math.max(128, Math.min(400, mb))); if (conCache) ImageCache.limit = tope * 262144; };
  const medirRam = () => {
    const id = (window.REX_JUEGO || {}).id;
    if (id && !fijo && !document.hidden) fetch("/" + id + "/__rex/celular.json").then(r => r.json()).then(c => { if (c && c.libre > 0 && !fijo) ponerTope(peso + (c.libre - 600) / 2); }).catch(() => {});
  };
  ponerTope(tope); medirRam(); setInterval(medirRam, 20000);
  const pesar = () => {
    const r = pintor(), g = r && r.textureGC, l = r && (r.texture ? r.texture.managedTextures : r.textureManager && r.textureManager._managedTextures);
    if (!g || !l || typeof g.run !== "function") return;
    g.maxIdle = 36000; // diez minutos: el tope manda
    let mb = 0; const libres = [];
    l.forEach(t => {
      if (!t || t.framebuffer || t._glRenderTargets) return;
      const m = t.width * t.height * 4 / 1048576; mb += m;
      if (g.count - t.touched > 90) libres.push([t, m]);
    });
    peso = mb;
    if (mb > tope) {
      libres.sort((a, b) => a[0].touched - b[0].touched);
      for (const [t, m] of libres) { if (mb <= tope) break; t.touched = -1e9; mb -= m; }
      g.run();
    }
    guardadas.forEach((b, u) => { if (!enGrafica(b)) { guardadas.delete(u); b.destroy(); } });
  };
  window.REX_TOPE = mb => { fijo = !!mb; if (mb) ponerTope(mb); return tope; }; // para las pruebas

  /* ---------- 2. lejos de la pantalla ---------- */
  const SC = Sprite_Character.prototype, actualizar = SC.update;
  let cuadro = 0, en3D = false; // con un plugin 3D la cuenta de «lejos» no vale
  const lejos = s => {
    const p = s.parent, c = s._character;
    if (!p || !c || c === $gamePlayer || !p.worldTransform || !("animationFrame" in p) || en3D) return false;
    const m = p.worldTransform;
    if (m.b || m.c || !(m.a > 0) || !(m.d > 0)) return false;
    // El margen cuenta el tamaño del dibujo y lo que los plugins le cuelgan (nombres, globos, luces).
    const w = Graphics.width, h = Graphics.height, x = c.screenX() * m.a + m.tx, y = c.screenY() * m.d + m.ty;
    const mx = 200 + s.width * m.a, my = 200 + s.height * m.d;
    return x < -mx || x > w + mx || y < -my || y > h + my;
  };
  // A cuántas pantallas del borde está (0 = a la vista). Hacia donde mira el jugador cuenta media pantalla menos.
  const distancia = s => {
    const c = s._character, m = s.parent && s.parent.worldTransform, a = (m && m.a) || 1, d = (m && m.d) || 1;
    const x = (c.screenX() * a + ((m && m.tx) || 0)) / Graphics.width, y = (c.screenY() * d + ((m && m.ty) || 0)) / Graphics.height;
    const v = $gamePlayer ? $gamePlayer.direction() : 0;
    return Math.max(0, -x - (v === 4 ? .5 : 0), x - 1 - (v === 6 ? .5 : 0), -y - (v === 8 ? .5 : 0), y - 1 - (v === 2 ? .5 : 0));
  };
  // Imagen por zonas: a más de una pantalla de distancia queda pendiente y se pide al acercarse.
  // Corriendo, esa pantalla son uno o dos segundos: de sobra para abrirla antes de que se vea.
  const ponerImagen = SC.setCharacterBitmap;
  if (typeof ponerImagen === "function") SC.setCharacterBitmap = function () {
    this._rexPendiente = !!(this._characterName && this._character && this._character !== $gamePlayer && !en3D && !ocupado(this) && distancia(this) > 1);
    if (!this._rexPendiente) { ponerImagen.apply(this, arguments); return cercana(this); }
    this.bitmap = ImageManager.loadBitmap("", "");
    this._isBigCharacter = ImageManager.isBigCharacter(this._characterName);
  };
  // MV guarda la imagen aunque la gráfica ya la soltara: al entrar a un mapa se abren aparte antes de mostrarlo.
  const cercana = s => { const b = s._bitmap, t = b && b.__baseTexture, r = pintor(); if (MV && ENOTRO && t && t._glTextures && r && !t._glTextures[r.CONTEXT_UID] && !b.__canvas && b.isReady()) reabrir(b); };
  const lista = ImageManager.isReady;
  if (MV && typeof lista === "function") ImageManager.isReady = function () {
    return lista.apply(this, arguments) && !(abriendo.size && SceneManager._scene instanceof Scene_Map && !SceneManager._scene.isActive() && [...abriendo].some(([b, i]) => b._image === i));
  };
  const ocupado = s => (s.isAnimationPlaying && s.isAnimationPlaying()) || (s.isBalloonPlaying && s.isBalloonPlaying()) || !!s._balloonSprite
    || !!(s._character.isAnimationPlaying && s._character.isAnimationPlaying()) || !!(s._character.isBalloonPlaying && s._character.isBalloonPlaying())
    || !!(s._character.animationId && s._character.animationId()) || !!(s._character.balloonId && s._character.balloonId());
  SC.update = function () {
    const f = lejos(this);
    if (f !== !!this._rexLejos) {
      if (f && !this.renderable) return actualizar.apply(this, arguments); // lo escondió un plugin
      this._rexLejos = f; this.renderable = !f;
      this._rexTurno = this._character._eventId || 0; // cada uno en su cuadro, no todos a la vez
    }
    if (this._rexPendiente && (!f || ((cuadro + this._rexTurno) % 8 === 0 && distancia(this) <= 1))) this.setCharacterBitmap();
    if (f && (cuadro + this._rexTurno) % 8 && !ocupado(this)) return;
    actualizar.apply(this, arguments);
    if (f) this.visible = false; // así tampoco se calcula dónde va; al acercarse, el motor la vuelve a mostrar
    // Lo que está cerca no se borra de la gráfica por llevar un minuto sin verse; lo lejano sí, y se vuelve a abrir al acercarse.
    const b = f && !this._rexPendiente && this._bitmap, r = b && pintor(), t = r && r.textureGC && (b._baseTexture || b.__baseTexture);
    if (!t || !t._glTextures || distancia(this) > 1) return;
    if (t.touched && t._glTextures[r.CONTEXT_UID]) t.touched = r.textureGC.count;
    else if (ENOTRO && !(MV ? b.__canvas : b._canvas)) reabrir(b); // ojo: en MV, leer «_canvas» lo crea
  };

  // «¿Quién está en esta casilla?»: cada personaje que camina lo pregunta varias veces y el motor copiaba
  // la lista entera de eventos en cada pregunta. Aquí se recorre sin copiarla.
  const GM = Game_Map.prototype, eventos = GM.events;
  [["eventsXy", "pos"], ["eventsXyNt", "posNt"]].forEach(([n, casilla]) => {
    const o = GM[n];
    if (typeof o === "function" && typeof Game_CharacterBase.prototype[casilla] === "function") GM[n] = function (x, y) {
      if (this.events !== eventos || !this._events) return o.apply(this, arguments);
      const r = [], l = this._events;
      for (let i = 0; i < l.length; i++) { const e = l[i]; if (e && e[casilla](x, y)) r.push(e); }
      return r;
    };
  });

  // Lo mismo con «¿arrancó algún evento?», que se pregunta unas nueve veces por cuadro.
  const alguno = GM.isAnyEventStarting;
  if (typeof alguno === "function") GM.isAnyEventStarting = function () {
    if (this.events !== eventos || !this._events) return alguno.apply(this, arguments);
    const l = this._events;
    for (let i = 0; i < l.length; i++) if (l[i] && l[i].isStarting()) return true;
    return false;
  };

  /* ---------- 2b. filtros que no cambian nada ---------- */
  // El motor pinta la pantalla entera en una copia y la vuelve a pintar por cada filtro (tono, destello, fundido),
  // tres veces por cuadro aunque estén en cero. En las gráficas flojas eso es lo que más pesa: en cero, se saltan.
  const cero = v => !v || !(v[0] || v[1] || v[2] || v[3]);
  const quieto = f => { const u = f.uniforms; return !u.hue && cero(u.colorTone) && !(u.blendColor && u.blendColor[3]) && u.brightness === 255; };
  const UNA = [1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 1, 0];
  const igual = f => { const m = f.uniforms.m || f._matrix; return !!m && UNA.every((v, i) => Math.abs(m[i] - v) < 1e-6); };
  const saltar = (f, nada) => { let si = true; if (f) Object.defineProperty(f, "enabled", { configurable: true, get: () => si && !nada(f), set: v => { si = v; } }); };
  const tras = (P, n, campo, clase, nada) => {
    const o = P && P[n];
    if (typeof o === "function") P[n] = function () { const r = o.apply(this, arguments), f = this[campo]; if (f && clase && f.constructor === clase) saltar(f, nada); return r; };
  };
  if (window.ColorFilter && /uniform float brightness/.test(ColorFilter.prototype._fragmentSrc ? ColorFilter.prototype._fragmentSrc() : "")) {
    tras(window.Scene_Base && Scene_Base.prototype, "createColorFilter", "_colorFilter", ColorFilter, quieto);
    tras(Spriteset_Base.prototype, "createBaseFilters", "_baseColorFilter", ColorFilter, quieto);
    tras(Spriteset_Base.prototype, "createOverallFilters", "_overallColorFilter", ColorFilter, quieto);
  } else tras(Spriteset_Base.prototype, "createWebGLToneChanger", "_toneFilter", window.ToneFilter, igual);
  // MV hace lo mismo con las ventanas, aunque no haya ninguna abierta.
  const WL = window.WindowLayer && WindowLayer.prototype, conVentanas = WL && WL.renderWebGL;
  if (typeof conVentanas === "function") WL.renderWebGL = function (r) {
    if (!this.visible || !this.renderable) return;
    for (const c of this.children) if (c._isWindow && c.visible && c.openness > 0) return conVentanas.apply(this, arguments);
    for (const c of this.children) if (!c._isWindow) c.renderWebGL(r);
  };

  /* ---------- 3. pasos por cuadro ---------- */
  const SM = SceneManager;
  if (typeof SM.updateMain === "function" && /_accumulator/.test(SM.updateMain) && typeof SM.updateInputData === "function") SM.updateMain = function () {
    const ahora = performance.now(), ms = ahora - (this._rexAntes || ahora), dt = this._deltaTime * 1000;
    this._rexAntes = ahora; this._currentTime = ahora;
    let pasos = 1;
    // Cuadro normal de 60: un paso justo. Antes, por décimas, salían cuadros con 0 pasos y otros con 2.
    if (ms < dt * .85 || ms > dt * 1.15) {
      this._accumulator += Math.min(ms, 250) / 1000;
      pasos = Math.floor(this._accumulator / this._deltaTime);
      this._accumulator -= pasos * this._deltaTime;
      pasos = Math.min(pasos, 4);
    }
    while (pasos-- > 0) { this.updateInputData(); this.changeScene(); this.updateScene(); }
    this.renderScene();
    this.requestUpdate();
  };
  const escena = SM.updateScene;
  SM.updateScene = function () { if (cuadro % 60 === 0) pesar(); if (cuadro++ % 300 === 0) en3D = !!(window.mv3d || window.mz3d || window.BABYLON || window.THREE); for (let i = this._scene && this._scene.isActive && !this._scene.isActive() ? 4 : 1; i > 0 && porSubir.length; i--) subir(); return escena.apply(this, arguments); };
})();
