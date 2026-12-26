// REX en el teléfono · RPG Maker MV/MZ sin tirones en mapas grandes.
// Se activa cuando ya existe el motor y ANTES de los plugins del juego: si un plugin cambia lo mismo, manda el plugin.
// 1. Imágenes: se abren en otro hilo. Antes el juego se paraba entero la primera vez que dibujaba cada una.
// 2. Personajes y objetos lejos de la pantalla: no se dibujan y se actualizan menos seguido.
//    Lo que hacen (mover, eventos en paralelo) no cambia: eso vive en Game_Event y aquí no se toca.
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
  if (window.createImageBitmap && window.fetch && typeof alCargar === "function") Bitmap.prototype._onLoad = function () {
    const img = this._image, px = img ? img.width * img.height : 0;
    // Las chicas se abren en un momento; pasado el tope de memoria, como siempre.
    if (px < 150000 || enEspera + px > TOPE || !pintor() || !pintor().gl) return alCargar.apply(this, arguments);
    enEspera += px;
    let hecho = false;
    const seguir = b => {
      if (hecho) { if (b) b.close(); return; }
      hecho = true; clearTimeout(reloj);
      // El juego la soltó (cambió de mapa) o ya no es la misma: no se guarda nada.
      if (b && this._image === img && b.width * b.height === px) listas.set(img, b); else { enEspera -= px; if (b) b.close(); }
      if (this._image !== img) return;
      alCargar.call(this);
      if (listas.has(img) && /img\/(characters|tilesets|parallaxes)\//.test(this._url || "")) porSubir.push(this);
    };
    const reloj = setTimeout(seguir, 3000); // si algo se atasca, el juego sigue como siempre
    fetch(img.src).then(r => r.blob()).then(b => createImageBitmap(b, { premultiplyAlpha: "premultiply" })).then(seguir, () => seguir());
  };
  // Las del mapa pasan a la gráfica antes de que hagan falta, una por cuadro (mientras carga el mapa, de a cuatro).
  const subir = () => {
    const b = porSubir.shift(), t = b && (b._baseTexture || b.__baseTexture), r = pintor();
    if (!t || !listas.has(b._image) || !r) return;
    if (b.checkDirty) b.checkDirty(); // MV la subía otra vez al dibujarla
    try { if (r.texture && r.texture.bind) r.texture.bind(t, 0); else if (r.bindTexture) r.bindTexture(t); } catch (e) { /* se subirá al dibujarla */ }
  };
  // Fotos y fondos que se cargaron y nadie dibujó en un minuto: se suelta su memoria (el juego las abre como siempre).
  let vistas = new Set();
  setInterval(() => { vistas.forEach(i => { const b = soltar(i); if (b) b.close(); }); vistas = new Set(listas.keys()); }, 30000);
  if (window.ImageCache && ImageCache.limit === 10 * 1000 * 1000 && RAM >= 4) ImageCache.limit = (RAM >= 6 ? 30 : 20) * 1e6;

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
    if (f && (cuadro + this._rexTurno) % 8 && !ocupado(this)) return;
    actualizar.apply(this, arguments);
    if (f) this.visible = false; // así tampoco se calcula dónde va; al acercarse, el motor la vuelve a mostrar
    // Que no se borre de la gráfica por llevar un minuto sin verse.
    const r = f && pintor(), t = r && r.textureGC && this._bitmap && (this._bitmap._baseTexture || this._bitmap.__baseTexture);
    if (t && t.touched) t.touched = r.textureGC.count;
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
