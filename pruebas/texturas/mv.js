// Uso: node mv.js <corescript de MV> [carpeta para las fotos]
// Abre el motor libre de MV con y sin texturas mejoradas: mapa, personaje, dibujo, tono y menú.
// La «mejorada» es la misma imagen con rayas de un punto: si llega de verdad al doble, se ven. CAZU
const fs = require('fs'), path = require('path'), os = require('os'), assert = require('assert');
const { chromium } = require('playwright');
const { crearMV } = require('../juegos/muestras/rpgmv.js');
const [CORE, FOTO] = process.argv.slice(2).map(p => path.resolve(p));
const d = fs.mkdtempSync(path.join(os.tmpdir(), 'rexmv')), www = path.join(d, 'www');
crearMV(d, { core: CORE, nw: false, letra: '/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf' });
const json = (f, c) => { const p = path.join(www, 'data', f), v = JSON.parse(fs.readFileSync(p)); c(v); fs.writeFileSync(p, JSON.stringify(v)); };
json('Tilesets.json', t => { t[1].tilesetNames[4] = 'Piso'; t[1].flags = Array(8192).fill(0); });
json('Map001.json', m => { for (let i = 0; i < 17 * 13; i++) m.data[i] = 1536; });
json('Actors.json', a => { a[1].characterName = 'Heroe'; });
const LISTA = { 'img/tilesets/piso.png': 'img/tilesets/Piso.png.webp', 'img/characters/heroe.png': 'img/characters/Heroe.png.webp', 'img/pictures/ana.png': 'img/pictures/Ana.png.webp' };

(async () => {
  const nav = await chromium.launch({ args: ['--allow-file-access-from-files', '--use-gl=swiftshader', '--enable-unsafe-swiftshader'] });
  const p0 = await nav.newPage();
  const png = (w, h, color, raya) => p0.evaluate(([w, h, color, raya]) => { const c = document.createElement('canvas'); c.width = w; c.height = h; const x = c.getContext('2d'); x.fillStyle = color; x.fillRect(0, 0, w, h); if (raya) { x.fillStyle = raya; for (let i = 0; i < w; i += 2) x.fillRect(i, 0, 1, h); } return c.toDataURL().split(',')[1]; }, [w, h, color, raya]);
  const pon = async (f, ...a) => { const p = path.join(www, f); fs.mkdirSync(path.dirname(p), { recursive: true }); fs.writeFileSync(p, Buffer.from(await png(...a), 'base64')); };
  for (const [f, w, h, c, r] of [['img/tilesets/Piso.png', 384, 768, '#406080', '#a0c0e0'], ['img/characters/Heroe.png', 576, 384, '#804040', '#ffa0a0'], ['img/pictures/Ana.png', 200, 200, '#408040', '#a0ffa0']]) {
    await pon(f, w, h, c); await pon(`rex_hd/${f}.webp`, w * 2, h * 2, c, r);
  }
  const r = [];
  for (const con of [false, true]) {
    if (con) fs.writeFileSync(path.join(www, 'js/plugins/REX_Texturas.js'), fs.readFileSync(path.join(__dirname, '../../src-tauri/recursos/REX_Texturas.js'), 'utf8').replace(/\/\*REX_LISTA\*\/.*?\/\*FIN\*\//, JSON.stringify(LISTA)));
    fs.writeFileSync(path.join(www, 'js/plugins.js'), 'var $plugins =\n[\n' + (con ? '{"name":"REX_Texturas","status":true,"description":"","parameters":{}}\n' : '') + '];\n');
    const p = await nav.newPage({ viewport: { width: 1632, height: 1248 }, screen: { width: 1632, height: 1248 } });
    const malas = []; p.on('pageerror', e => malas.push(e.message)); p.on('console', m => /\[REX\]/.test(m.text()) && malas.push(m.text()));
    const espera = f => p.waitForFunction(f, null, { timeout: 30000 });
    const foto = async n => { await p.waitForTimeout(700); const b = await p.screenshot(FOTO ? { path: path.join(FOTO, `mv_${n}${+con}.png`) } : {}); return p0.evaluate(async b => { const i = new Image(); i.src = 'data:image/png;base64,' + b; await i.decode(); const c = document.createElement('canvas'); c.width = i.width; c.height = i.height; const x = c.getContext('2d'); x.drawImage(i, 0, 0); const q = (a, b) => [...x.getImageData(a, b, 1, 1).data].slice(0, 3); return { piso: [q(100, 100), q(101, 100)], ana: [q(1200, 700), q(1201, 700)], heroe: [q(816, 600), q(817, 600)], orilla: [q(1098, 700), q(1102, 700), q(1498, 700), q(1502, 700)] }; }, b.toString('base64')); };
    await p.goto('file://' + www + '/index.html?webgl');
    await espera(() => window.SceneManager && SceneManager._scene instanceof Scene_Title && SceneManager._scene.isActive());
    await p.evaluate(() => { if (!Graphics._stretchEnabled) Graphics._switchStretchMode(); DataManager.setupNewGame(); SceneManager.goto(Scene_Map); });
    await espera(() => SceneManager._scene instanceof Scene_Map && SceneManager._scene.isActive());
    await p.evaluate(() => $gameScreen.showPicture(1, 'Ana', 0, 550, 250, 100, 100, 255, 0));
    const mapa = await foto('mapa');
    await p.evaluate(() => $gameScreen.startTint([-60, -60, -60, 0], 1));
    const tono = await foto('tono');
    const medidas = await p.evaluate(() => [Graphics._renderer.resolution, Graphics._canvas.style.width, ImageManager.loadPicture('Ana').width, Graphics._renderer.gl.getError()]);
    await p.evaluate(() => SceneManager.push(Scene_Menu)); await espera(() => SceneManager._scene instanceof Scene_Menu && SceneManager._scene.isActive()); await foto('menu');
    assert.deepStrictEqual(malas, []); r.push({ mapa, tono, medidas }); await p.close();
  }
  await nav.close();
  const [a, b] = r, igual = ([x, y]) => x.every((v, i) => Math.abs(v - y[i]) < 12);
  assert.deepStrictEqual(a.medidas, [1, '1632px', 200, 0]); assert.deepStrictEqual(b.medidas, [2, '1632px', 200, 0]);
  for (const e of ['mapa', 'tono']) for (const q of ['piso', 'ana', 'heroe']) { assert(igual(a[e][q]), `${e} ${q} sin`); assert(!igual(b[e][q]), `${e} ${q}: no llegó la mejorada ${JSON.stringify(b[e][q])}`); }
  // El dibujo empieza y termina en el mismo sitio (fuera se ve el piso, azul; dentro, verde).
  for (const v of [a, b]) { const [f1, d1, d2, f2] = v.mapa.orilla; assert(f1[2] > f1[1] && d1[1] > d1[2] && d2[1] > d2[2] && f2[2] > f2[1], JSON.stringify(v.mapa.orilla)); }
  console.log('✓ MV: mapa, personaje y dibujo mejorados, en su sitio, con tono de pantalla y menú');
})().catch(e => { console.error(e); process.exit(1); });
