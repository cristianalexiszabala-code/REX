// Uso: node tyrano.js <copia de TyranoScript> [carpeta para las fotos]
// (git clone https://github.com/ShikemokuMK/tyranoscript)
// Abre el motor real con y sin texturas mejoradas: fondo, personaje, botón, guardar y su foto.
// La «mejorada» es la misma imagen al doble con rayas de un punto: si llega de verdad, se ven. CAZU
const fs = require('fs'), path = require('path'), os = require('os'), assert = require('assert');
const { chromium } = require('playwright');
const [MOTOR, FOTO] = process.argv.slice(2).map(p => path.resolve(p));
const d = fs.mkdtempSync(path.join(os.tmpdir(), 'rexty'));

(async () => {
  fs.cpSync(MOTOR, d, { recursive: true });
  const nav = await chromium.launch({ args: ['--allow-file-access-from-files'] });
  const p0 = await nav.newPage();
  await p0.goto('file://' + d + '/readme.txt');
  // Al doble, con rayas rojas de un punto.
  const imagenes = ['bgimage', 'fgimage', 'image'].flatMap(c => fs.readdirSync(path.join(d, 'data', c), { recursive: true }).map(f => `data/${c}/${f}`.replace(/\\/g, '/'))).filter(f => /\.(png|jpe?g)$/i.test(f));
  const LISTA = {};
  for (const f of imagenes) {
    const r = await p0.evaluate(async u => {
      const i = new Image(); i.src = u; await i.decode();
      const c = document.createElement('canvas'); c.width = i.width * 2; c.height = i.height * 2;
      const x = c.getContext('2d'); x.drawImage(i, 0, 0, c.width, c.height);
      x.globalCompositeOperation = 'source-atop'; x.fillStyle = 'rgba(255,0,0,.5)'; for (let k = 0; k < c.width; k += 2) x.fillRect(k, 0, 1, c.height);
      return [c.toDataURL('image/webp').split(',')[1], i.width, i.height];
    }, 'file://' + path.join(d, f));
    const hd = path.join(d, 'rex_hd', f + '.webp'); fs.mkdirSync(path.dirname(hd), { recursive: true }); fs.writeFileSync(hd, Buffer.from(r[0], 'base64'));
    LISTA[f.toLowerCase()] = [f + '.webp', r[1], r[2]];
  }
  const html = path.join(d, 'index.html'), original = fs.readFileSync(html, 'utf8');
  fs.mkdirSync(path.join(d, 'data/others'), { recursive: true });
  fs.writeFileSync(path.join(d, 'data/others/REX_Texturas_tyrano.js'), fs.readFileSync(path.join(__dirname, '../../src-tauri/recursos/REX_Texturas_tyrano.js'), 'utf8').replace(/\/\*REX_LISTA\*\/.*?\/\*FIN\*\//, () => JSON.stringify(LISTA)));

  const r = [];
  for (const con of [false, true]) {
    fs.writeFileSync(html, con ? original.replace('</body>', '<script src="./data/others/REX_Texturas_tyrano.js"></script><!--REX-TEXTURAS-->\n</body>') : original);
    const p = await nav.newPage({ viewport: { width: 1280, height: 720 }, deviceScaleFactor: 2 });
    const malas = []; p.on('pageerror', e => malas.push(e.message));
    await p.goto('file://' + d + '/index.html');
    const escena = n => p.waitForFunction(n => window.TYRANO && TYRANO.kag && TYRANO.kag.stat.current_scenario.indexOf(n) >= 0, n, { timeout: 30000 });
    await escena('title'); await p.waitForTimeout(2500);
    const medir = () => p.evaluate(() => [...document.querySelectorAll('#tyrano_base img, #tyrano_base [style*="background-image"]')].filter(e => e.getBoundingClientRect().width).map(e => {
      const b = e.getBoundingClientRect(), fondo = e.style.backgroundImage;
      return { que: (e.getAttribute('src') || fondo).replace(/.*data\//, '').replace(/.*rex_hd\/data\//, '').replace(/\.webp|["')]/g, ''), caja: [b.x, b.y, b.width, b.height].map(Math.round), natural: e.naturalWidth || 0, hd: /rex_hd/.test(e.currentSrc || fondo) };
    }));
    const foto = async n => { if (FOTO) await p.screenshot({ path: path.join(FOTO, `tyrano_${n}_${con ? 'con' : 'sin'}.png`) }); };
    const titulo = await medir(); await foto('titulo');
    await p.evaluate(() => TYRANO.kag.ftag.startTag('jump', { storage: 'scene1.ks' }));
    await escena('scene1'); await p.waitForTimeout(1500);
    // Avanza hasta que haya fondo y personaje.
    for (let i = 0; i < 25 && !(await p.evaluate(() => [...document.querySelectorAll('#tyrano_base img')].some(e => /chara/.test(e.src) && e.getBoundingClientRect().width))); i++) { await p.mouse.click(640, 400); await p.waitForTimeout(500); }
    await p.waitForTimeout(2000);
    const juego = await medir(); await foto('escena');
    const guardado = await p.evaluate(() => new Promise(res => {
      const m = TYRANO.kag.menu, capas = JSON.stringify(TYRANO.kag.layer.getLayeyHtml());
      m.snapSave('prueba', () => res({ capas, foto: m.snap.img_data }));
    }));
    if (FOTO) fs.writeFileSync(path.join(FOTO, `tyrano_miniatura_${con ? 'con' : 'sin'}.png`), Buffer.from((guardado.foto || '').split(',')[1] || '', 'base64'));
    assert(!/rex_hd|data-rex|srcset/.test(guardado.capas), 'la partida nombra a REX');
    assert.deepStrictEqual(malas, []);
    r.push({ titulo, juego, miniatura: guardado.foto }); await p.close();
  }
  await nav.close();
  const [a, b] = r;
  assert(a.miniatura && a.miniatura === b.miniatura, 'la foto de la partida cambió');
  for (const e of ['titulo', 'juego']) {
    const quita = v => v.map(({ hd, ...x }) => x);
    assert.deepStrictEqual(quita(b[e]), quita(a[e]), `${e}: algo cambió de sitio o de tamaño`);
    assert(!a[e].some(x => x.hd) && b[e].some(x => x.hd), `${e}: no llegó la mejorada`);
    console.log(e, b[e].map(x => `${x.que}${x.hd ? ' ✓' : ''}`).join(', '));
  }
  console.log('✓ Tyrano: mismo sitio y tamaño, y la partida guardada no nombra a REX');
})().catch(e => { console.error(e); process.exit(1); });
