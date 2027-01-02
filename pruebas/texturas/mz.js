// Uso: node mz.js <pixi.js 5.2.4 (npm)> [carpeta para la foto]
// El motor de MZ no es libre, así que aquí hay una imitación mínima con las mismas piezas que toca
// REX_Texturas.js (Bitmap, Graphics, Tilemap.Layer/Renderer) sobre el PixiJS que usa MZ.
// Comprueba que nada cambia de sitio ni de tamaño y que llega la imagen grande. CAZU
const fs = require('fs'), path = require('path'), os = require('os'), assert = require('assert');
const { chromium } = require('playwright');
const [PIXI, FOTO] = process.argv.slice(2).map(p => path.resolve(p));
const PLUGIN = path.join(__dirname, '../../src-tauri/recursos/REX_Texturas.js');

const motor = () => {
  window.Graphics = { _width: 816, _height: 624, _canvas: document.createElement('canvas') };
  Graphics._updateCanvas = function() { this._canvas.width = this._width; this._canvas.height = this._height; this._canvas.style.width = this._canvas.width * 2 + 'px'; };
  Graphics._createPixiApp = function() { this._app = new PIXI.Application({ view: this._canvas, autoStart: false }); };
  window.Bitmap = function() {};
  Bitmap.load = function(url) { const b = new Bitmap(); b._url = url; b._image = new Image(); b._image.onload = () => b._createBaseTexture(b._image); b._image.src = url; return b; };
  Bitmap.prototype._createBaseTexture = function(s) { this._baseTexture = new PIXI.BaseTexture(s); this._baseTexture.mipmap = false; this._baseTexture.width = s.width; this._baseTexture.height = s.height; };
  window.Tilemap = function() {};
  Tilemap.Renderer = function() { this._internalTextures = [0, 1, 2].map(() => { const t = new PIXI.BaseRenderTexture(); t.setSize(2048, 2048); t.scaleMode = PIXI.SCALE_MODES.NEAREST; t.framebuffer.resize(2048, 2048); return t; }); };
  Tilemap.Renderer.prototype.updateTextures = function(r, images) {
    images.forEach((im, i) => { r.texture.bind(this._internalTextures[i >> 2], 0); r.gl.pixelStorei(r.gl.UNPACK_PREMULTIPLY_ALPHA_WEBGL, 1); r.gl.texSubImage2D(r.gl.TEXTURE_2D, 0, 1024 * (i % 2), 1024 * ((i >> 1) % 2), r.gl.RGBA, r.gl.UNSIGNED_BYTE, im); });
  };
  Tilemap.Layer = function(im) { this._images = im; this._needsTexturesUpdate = true; };
  Tilemap.Layer.prototype.render = function(r, tr) { if (this._needsTexturesUpdate) { tr.updateTextures(r, this._images); this._needsTexturesUpdate = false; } };
};
const jugar = async () => {
  Graphics._createPixiApp(); Graphics._app.renderer.resize(816, 624); Graphics._updateCanvas();
  document.body.appendChild(Graphics._canvas);
  const r = Graphics._app.renderer, tr = new Tilemap.Renderer(), b = Bitmap.load('img/pictures/Ana.png');
  const espera = ms => new Promise(f => setTimeout(f, ms));
  while (!b._baseTexture) await espera(10);
  const capa = new Tilemap.Layer([b._image, b._image]); capa.render(r, tr);
  await espera(400);
  const esc = new PIXI.Container();
  // Un cuadro de una hoja (como un personaje) y el mapa desde la segunda hoja interna, con un filtro encima.
  const s = new PIXI.Sprite(new PIXI.Texture(b._baseTexture, new PIXI.Rectangle(32, 0, 32, 64))); s.position.set(100, 100);
  const m = new PIXI.Sprite(new PIXI.Texture(tr._internalTextures[0], new PIXI.Rectangle(1024, 0, 64, 64))); m.position.set(200, 100);
  esc.addChild(s, m); esc.filters = [new PIXI.filters.AlphaFilter(1)];
  capa.render(r, tr); r.render(esc);
  const px = new Uint8Array(4 * r.view.width * r.view.height); r.gl.readPixels(0, 0, r.view.width, r.view.height, r.gl.RGBA, r.gl.UNSIGNED_BYTE, px);
  const k = r.view.width / 816, en = (x, y) => { const i = 4 * ((r.view.height - 1 - Math.floor(y * k)) * r.view.width + Math.floor(x * k)); return [px[i], px[i + 1], px[i + 2]]; };
  const caja = x0 => { let a = [1e9, 1e9, 0, 0]; for (let y = 90; y < 180; y += .5) for (let x = x0; x < x0 + 90; x += .5) if (en(x, y).some(v => v)) a = [Math.min(a[0], x), Math.min(a[1], y), Math.max(a[2], x), Math.max(a[3], y)]; return a; };
  return { k, css: r.view.style.width, error: r.gl.getError(), ancho: b._baseTexture.width, sprite: caja(95), mapa: caja(195), fino: [en(110, 110), en(110.5, 110)], finoMapa: [en(210, 110), en(210.5, 110)] };
};

(async () => {
  const d = fs.mkdtempSync(path.join(os.tmpdir(), 'rexmz'));
  const nav = await chromium.launch({ args: ['--allow-file-access-from-files', '--use-gl=swiftshader', '--enable-unsafe-swiftshader'] });
  const p0 = await nav.newPage();
  // Original: gris liso. Mejorada: rayas de un punto, que solo se ven si de verdad llegó al doble.
  const png = (w, h, rayas) => p0.evaluate(([w, h, rayas]) => { const c = document.createElement('canvas'); c.width = w; c.height = h; const x = c.getContext('2d'); x.fillStyle = '#808080'; x.fillRect(0, 0, w, h); if (rayas) { x.fillStyle = '#ff0000'; for (let i = 0; i < w; i += 2) x.fillRect(i, 0, 1, h); } return c.toDataURL().split(',')[1]; }, [w, h, rayas]);
  for (const [f, a] of [['img/pictures/Ana.png', [64, 64, false]], ['rex_hd/img/pictures/Ana.png.webp', [128, 128, true]]]) { fs.mkdirSync(path.dirname(path.join(d, f)), { recursive: true }); fs.writeFileSync(path.join(d, f), Buffer.from(await png(...a), 'base64')); }
  fs.writeFileSync(path.join(d, 'i.html'), '<body></body>');
  const r = [];
  for (const con of [false, true]) {
    const p = await nav.newPage({ viewport: { width: 1632, height: 1248 }, screen: { width: 1632, height: 1248 } });
    const malas = []; p.on('pageerror', e => malas.push(e.message)); p.on('console', m => /\[REX\]/.test(m.text()) && malas.push(m.text()));
    await p.goto('file://' + d + '/i.html');
    await p.addScriptTag({ path: PIXI }); await p.evaluate(motor);
    if (con) await p.addScriptTag({ content: fs.readFileSync(PLUGIN, 'utf8').replace(/\/\*REX_LISTA\*\/.*?\/\*FIN\*\//, '{"img/pictures/ana.png":"img/pictures/Ana.png.webp"}') });
    r.push(await p.evaluate(jugar));
    if (FOTO) await p.screenshot({ path: path.join(FOTO, `mz${+con}.png`) });
    assert.deepStrictEqual(malas, []);
  }
  await nav.close();
  const [a, b] = r; console.log(a, b);
  assert.deepStrictEqual([a.k, b.k], [1, 2]); assert.strictEqual(a.css, b.css); assert.strictEqual(b.error, 0); assert.strictEqual(b.ancho, 64);
  for (const q of ['sprite', 'mapa']) a[q].forEach((v, i) => assert(Math.abs(v - b[q][i]) <= .5, q));
  for (const q of ['fino', 'finoMapa']) { assert.deepStrictEqual(a[q][0], a[q][1]); assert.notDeepStrictEqual(b[q][0], b[q][1], q); }
  console.log('✓ MZ (imitación): mismo sitio, mismo tamaño y textura grande en personajes y mapa');
})().catch(e => { console.error(e); process.exit(1); });
