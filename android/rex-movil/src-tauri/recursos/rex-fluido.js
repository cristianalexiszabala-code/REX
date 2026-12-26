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
  const abrir = (mapa, origen, fin) => {
    const img = mapa._image, px = img ? img.width * img.height : 0;
    if (px < 150000 || enEspera + px > TOPE || !pintor() || !pintor().gl) return false;
    enEspera += px;
    let hecho = false;
    const seguir = b => {
      if (hecho) { if (b) b.close(); return; }
      hecho = true; clearTimeout(reloj);
      // El juego la soltó (cambió de mapa) o ya no es la misma: no se guarda nada.
      if (b && mapa._image === img && b.width * b.height === px) listas.set(img, b); else { enEspera -= px; if (b) b.close(); }
      if (mapa._image === img) fin(listas.has(img));
    };
    const reloj = setTimeout(seguir, 3000); // si algo se atasca, el juego sigue como siempre
    origen().then(b => createImageBitmap(b, { premultiplyAlpha: "premultiply" })).then(seguir, () => seguir());
    return true;
  };
  // Los MV viejos pasan todo por un lienzo: ahí abrirlas aparte no sirve de nada.
  const MV = !!window.Decrypter, ENOTRO = !!(window.createImageBitmap && window.fetch && typeof alCargar === "function" && Bitmap.prototype._createBaseTexture);
  const DEL_MAPA = /img\/(characters|tilesets|parallaxes)\//;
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
  const reabrir = b => {
    if (b._rexAbriendo || !b._image || listas.has(b._image)) return;
    const url = b._url || "", cifrada = window.Decrypter ? Decrypter.hasEncryptedImages && !Decrypter.checkImgIgnore(url) : !!(window.Utils && Utils.hasEncryptedImages && Utils.hasEncryptedImages());
    const origen = () => !cifrada ? fetch(url).then(r => r.blob())
      : fetch(window.Decrypter ? Decrypter.extToEncryptExt(url) : url + "_").then(r => r.arrayBuffer()).then(a => new Blob([window.Decrypter ? Decrypter.decryptArrayBuffer(a) : Utils.decryptArrayBuffer(a)]));
    b._rexAbriendo = abrir(b, origen, lista => { b._rexAbriendo = false; if (lista) porSubir.push(b); });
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
  };
  // Fotos y fondos que se cargaron y nadie dibujó en un minuto: se suelta su memoria (el juego las abre como siempre).
  let vistas = new Set();
  setInterval(() => { vistas.forEach(i => { const b = soltar(i); if (b) b.close(); }); vistas = new Set(listas.keys()); }, 30000);
  if (window.ImageCache && ImageCache.limit === 10 * 1000 * 1000 && RAM >= 4) ImageCache.limit = (RAM >= 6 ? 30 : 20) * 1e6;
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
    if (!this._rexPendiente) return ponerImagen.apply(this, arguments);
    this.bitmap = ImageManager.loadBitmap("", "");
    this._isBigCharacter = ImageManager.isBigCharacter(this._characterName);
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
  SM.updateScene = function () { if (cuadro++ % 300 === 0) en3D = !!(window.mv3d || window.mz3d || window.BABYLON || window.THREE); for (let i = this._scene && this._scene.isActive && !this._scene.isActive() ? 4 : 1; i > 0 && porSubir.length; i--) subir(); return escena.apply(this, arguments); };
})();
