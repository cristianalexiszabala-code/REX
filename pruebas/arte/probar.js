// Portada, fondo y logo de cada juego. Uso: node pruebas/arte/probar.js [carpeta-para-capturas]
const { chromium } = require('playwright');
const path = require('path'), assert = require('assert');
const URL_ = 'file://' + path.resolve(__dirname, '../../ui/index.html');
const capturas = process.argv[2];

const MALO = 'Juego <img src=x onerror="window.__xss=1">';
const JUEGOS = [['a', 'Stardew Valley', 'MonoGame', 300], ['b', 'Planet Lust', 'Unity', 200], ['c', 'Evenicle', 'AliceSoft', 100], ['d', MALO, 'Unity', 50]]
  .map(([id, nombre, motor, v]) => ({ id, nombre, motor, carpeta: 'C:\\j\\' + id, exe: 'C:\\j\\' + id + '\\g.exe', ultima_vez: v, minutos_jugados: 10, favorito: false, portada: '', tecnologias: [], acelerador: 'normal', ficha: null }));

async function entrar(p) {
  const apodo = p.locator('.rxp-capa input[placeholder*=apodo], .rxp-capa #rx3p-nom');
  if (await apodo.count()) await apodo.first().fill('Prueba');
  for (let i = 0; i < 6 && await p.locator('.rxp-capa .rxp-btn').count(); i++) {
    await p.evaluate(() => { const c = document.querySelector('.rxp-capa'); c?.querySelector('[data-meta][aria-pressed="false"]') && !c.querySelector('[data-meta][aria-pressed="true"]') && c.querySelector('[data-meta]').click(); });
    await p.evaluate(() => { const c = document.querySelector('.rxp-capa'); (c?.querySelector('.rx3p-pie .rxp-btn') || c?.querySelector('.rxp-btn'))?.click(); });
    await p.waitForTimeout(500);
  }
}

async function abrir(nav, errores, { tema = 'neon', ancho = 1400, internet = true } = {}) {
  const ctx = await nav.newContext({ viewport: { width: ancho, height: 900 }, userAgent: 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) Edg/140' });
  // Miniaturas «de internet»: un degradado servido sin salir a la red.
  await ctx.route('https://img.test/**', r => r.fulfill({ contentType: 'image/svg+xml', body: '<svg xmlns="http://www.w3.org/2000/svg" width="300" height="170"><rect width="300" height="170" fill="#2b8a7e"/><circle cx="220" cy="60" r="44" fill="#ffd23d"/></svg>' }));
  await ctx.addInitScript(({ juegos, tema, internet }) => {
    localStorage.setItem('rex-idioma-elegido', '1'); localStorage.setItem('rex.linux.avisoVisto', '1');
    localStorage.setItem('rex.tutorial', '{"pc":1,"cel":1,"que":1}'); sessionStorage.setItem('rex-saludo', '1');
    localStorage.setItem('rex-pref', JSON.stringify({ tema }));
    if (!internet) { const g = Storage.prototype.getItem; Storage.prototype.getItem = function (k) { return String(k).startsWith('rex.ajustes.') ? '{"jg.arteInternet":false,"_mig":1}' : g.call(this, k); }; }
    window.__llamadas = []; window.__max = 0; let dentro = 0;
    const marcas = { d: { portada: '', fondo: '', logo: '', buscado: 1, internet: true, v: 1 } };
    const pintar = async (w, h, texto, color) => {
      const c = new OffscreenCanvas(w, h), g = c.getContext('2d');
      if (color) { const d = g.createLinearGradient(0, 0, w, h); d.addColorStop(0, color); d.addColorStop(1, '#f4e7b0'); g.fillStyle = d; g.fillRect(0, 0, w, h); g.fillStyle = 'rgba(255,255,255,.55)'; for (let i = 0; i < 14; i++) g.fillRect(i * w / 14, h - 40 - (i * 67) % (h * .7), w / 30, h); }
      g.fillStyle = '#fff'; g.strokeStyle = '#3a1070'; g.lineWidth = h / 14; g.font = `900 ${h * (color ? .12 : .5)}px sans-serif`; g.textAlign = 'center'; g.textBaseline = 'middle';
      g.strokeText(texto, w / 2, h / 2, w * .9); g.fillText(texto, w / 2, h / 2, w * .9);
      return (await c.convertToBlob({ type: 'image/png' })).arrayBuffer();
    };
    const copia = m => JSON.parse(JSON.stringify(m));
    const R = {
      biblioteca_listar: () => copia(juegos),
      arte_lista: () => copia(marcas),
      arte_auto: async ({ id, internet }) => {
        window.__max = Math.max(window.__max, ++dentro); await new Promise(r => setTimeout(r, 250)); dentro--;
        if (id === 'c') throw 'No pude leer la carpeta';
        const v = (marcas[id]?.v || 0) + 1, viejo = marcas[id] || {};
        // a: todo del juego · b: solo logo · el resto nada
        const de = id === 'a' ? { portada: internet ? 'steam' : '', fondo: 'juego', logo: 'juego' } : { portada: '', fondo: '', logo: id === 'b' ? 'vndb' : '' };
        for (const t of ['portada', 'fondo', 'logo']) if (['mia', 'quitada'].includes(viejo[t])) de[t] = viejo[t];
        marcas[id] = { ...de, buscado: 1, internet, v };
        if (de.portada) juegos.find(j => j.id === id).portada = 'https://img.test/portada.svg';
        return { juego: copia(juegos.find(j => j.id === id)), arte: copia(marcas[id]) };
      },
      arte_leer: ({ id, tipo }) => tipo === 'fondo' ? pintar(1600, 600, 'fondo ' + id, '#5b2fa8') : pintar(600, 220, id === 'a' ? 'STARDEW' : 'LOGO ' + id),
      arte_poner: ({ id, tipo, datos, url, quitar }) => {
        window.__puesto = { id, tipo, datos: datos && datos.slice(0, 23), url, quitar };
        const m = marcas[id] ||= { portada: '', fondo: '', logo: '', buscado: 1, internet: true, v: 0 }, j = juegos.find(j => j.id === id);
        m[tipo] = quitar ? 'quitada' : datos ? 'mia' : url ? 'steam' : 'juego'; m.v++;
        if (tipo === 'portada') { j.portada = datos || (url ? url : ''); j.portada_propia = !!datos; }
        return { juego: copia(j), arte: copia(m) };
      },
      arte_opciones: ({ nombre }) => {
        if (nombre === 'nada') return [];
        if (nombre === 'mal') throw 'Steam no respondió';
        const img = n => ({ mini: `https://img.test/${n}.svg`, grande: `https://img.test/${n}-g.svg` });
        return [{ nombre: nombre + ' <img src=x onerror="window.__xss=2">', sitio: 'Steam', portadas: [img(1), img(2)], fondos: [img(3)], logos: [img(4)] }];
      },
    };
    window.__TAURI__ = { core: { invoke: async (c, a) => { window.__llamadas.push([c, a]); if (R[c]) return R[c](a); throw 'sin simular'; } }, event: { listen: async () => () => {} } };
  }, { juegos: JUEGOS, tema, internet });
  const p = await ctx.newPage();
  p.on('pageerror', e => errores.push(String(e)));
  p.on('console', m => m.type() === 'error' && !/ERR_FILE_NOT_FOUND|Failed to load resource|sin simular/.test(m.text()) && errores.push(m.text()));
  await p.goto(URL_); await p.waitForTimeout(900);
  await entrar(p);
  await p.keyboard.press('Escape');
  await p.waitForTimeout(1500);
  await p.evaluate(() => { window.RexRecorrido?.cerrar?.(); ir('inicio'); });
  await p.waitForTimeout(2500);
  return p;
}
const autos = p => p.evaluate(() => window.__llamadas.filter(x => x[0] === 'arte_auto').map(x => x[1]));
const foto = async (p, n) => { if (capturas) { await p.waitForTimeout(900); await p.screenshot({ path: path.join(capturas, n + '.png') }); } };
const abrirJuego = async (p, id) => { await p.evaluate(() => ir('biblioteca')); await p.waitForTimeout(500); await p.evaluate(id => abrirDetalle(id), id); await p.locator('#detNombre').waitFor(); await p.waitForTimeout(700); };
const leerCabecera = () => [document.querySelector('#detalle').classList.contains('ar-con-fondo'), !document.querySelector('#detLogo').hidden];
// Las imágenes llegan un momento después: se espera hasta 8 s antes de dar el resultado.
const conFondo = async (p, f, l) => { await p.waitForFunction(([f, l]) => document.querySelector('#detalle').classList.contains('ar-con-fondo') === f && !document.querySelector('#detLogo').hidden === l, [f, l], { timeout: 8000 }).catch(() => {}); assert.deepStrictEqual(await p.evaluate(leerCabecera), [f, l], 'cabecera'); };

(async () => {
  const nav = await chromium.launch(), errores = [];

  // Con el ajuste apagado nunca se pide internet.
  let p = await abrir(nav, errores, { internet: false });
  let l = await autos(p);
  assert(l.length >= 3 && l.every(x => x.internet === false), 'pidió internet con el ajuste apagado: ' + JSON.stringify(l));
  await p.context().close();
  console.log('ajuste apagado: ' + l.length + ' búsquedas, ninguna por internet');

  p = await abrir(nav, errores);
  l = await autos(p);
  assert.strictEqual(await p.evaluate(() => window.__max), 1, 'no va de uno en uno');
  assert(l.some(x => x.internet), 'no buscó en internet');
  const veces = l.map(x => x.id + x.internet);
  assert.strictEqual(new Set(veces).size, veces.length, 'repitió: ' + veces);
  assert.strictEqual(l.filter(x => x.id === 'c').length, 1, 'repitió un fallo');
  assert(!l.some(x => x.id === 'd'), 'buscó uno ya buscado');
  await p.evaluate(() => cargarBiblioteca()); await p.waitForTimeout(2500);
  assert.strictEqual((await autos(p)).length, l.length, 'repitió al recargar la biblioteca');
  console.log('automático: ' + veces.join(' '));

  await p.waitForFunction(() => document.querySelector('.heroe').classList.contains('ar-fondo') && document.querySelector('.rxi-seguir')?.classList.contains('ar-fondo'), null, { timeout: 8000 });
  await foto(p, 'inicio_neon_1400');
  await p.evaluate(() => ir('biblioteca')); await p.waitForTimeout(600);
  assert(await p.evaluate(() => !!document.querySelector('.juego[data-id=b] .tapa img.ar-tlogo')?.src.startsWith('blob:')), 'tarjeta sin logo');
  assert.strictEqual(await p.evaluate(() => document.querySelector('.juego[data-id=c] .tapa').textContent), 'E');
  assert(await p.evaluate(() => document.querySelector('.juego[data-id=a] .tapa').style.backgroundImage.includes('img.test')), 'no puso la portada encontrada');
  await foto(p, 'biblioteca_neon_1400');

  await abrirJuego(p, 'a'); await conFondo(p, true, true);
  await foto(p, 'juego_neon_1400');
  await p.evaluate(() => ir('rendimiento')); await p.waitForTimeout(400);
  assert(!await p.locator('#detLogo').isVisible(), 'el logo no se esconde en la cabecera corta');
  await foto(p, 'juego_corto_neon_1400');
  await abrirJuego(p, 'b'); await conFondo(p, false, true);
  await abrirJuego(p, 'c'); await conFondo(p, false, false);
  console.log('cabecera: con fondo y logo, solo logo y sin nada');

  // Ventana: archivo propio, quitar, automática.
  await abrirJuego(p, 'b');
  await p.click('#ptCambiar'); await p.waitForSelector('.ar-dlg[open]');
  const origen = t => p.textContent(`.ar-dlg section[data-t=${t}] .ar-origen`);
  const esperar = (t, texto) => p.waitForFunction(([t, x]) => document.querySelector(`.ar-dlg section[data-t=${t}] .ar-origen`).textContent === x, [t, texto], { timeout: 4000 });
  assert.strictEqual(await origen('logo'), 'VNDB'); assert.strictEqual(await origen('fondo'), 'Sin imagen');
  assert.strictEqual(await p.locator('.ar-dlg section[data-t=portada] [data-a=quitar]').count(), 0);
  const png = Buffer.from((await p.evaluate(() => { const c = document.createElement('canvas'); c.width = 3000; c.height = 1200; const g = c.getContext('2d'); g.fillStyle = '#c33764'; g.fillRect(0, 0, 3000, 1200); return c.toDataURL(); })).split(',')[1], 'base64');
  const elegir = async (t, file) => { const [fc] = await Promise.all([p.waitForEvent('filechooser'), p.click(`.ar-dlg section[data-t=${t}] [data-a=elegir]`)]); await fc.setFiles(file); };
  await elegir('fondo', { name: 'mio.png', mimeType: 'image/png', buffer: png });
  await esperar('fondo', 'Tuya');
  assert.strictEqual(await p.evaluate(() => window.__puesto.datos), 'data:image/webp;base64,');
  await conFondo(p, true, true);
  await elegir('portada', { name: 'mala.png', mimeType: 'image/png', buffer: Buffer.alloc(9 * 1024 * 1024) });
  assert(/8 MB/.test(await p.textContent('.ar-aviso')), 'no avisó del tamaño');
  await elegir('portada', { name: 'mala.png', mimeType: 'image/png', buffer: Buffer.from('no soy una imagen') });
  await p.waitForFunction(() => /No pude leer/.test(document.querySelector('.ar-aviso').textContent));
  await p.click('.ar-dlg section[data-t=fondo] [data-a=quitar]'); await esperar('fondo', 'Quitada');
  await conFondo(p, false, true);
  await p.click('.ar-dlg section[data-t=fondo] [data-a=auto]'); await esperar('fondo', 'Del juego');
  assert.deepStrictEqual(await p.evaluate(() => [window.__puesto.datos, window.__puesto.url, window.__puesto.quitar]), [null, null, false]);
  console.log('ventana: archivo, tamaño, archivo roto, quitar y automática');

  // Buscar y elegir.
  const estado = async (nombre, re) => { await p.fill('.ar-buscar input', nombre); await p.click('.ar-buscar form button'); await p.waitForFunction(r => new RegExp(r).test(document.querySelector('.ar-res').textContent), re); };
  await estado('nada', 'No encontré'); await estado('mal', 'Steam no respondió');
  await p.context().setOffline(true); await estado('algo', 'Sin internet'); await p.context().setOffline(false);
  await estado('Planet Lust', 'Planet Lust');
  await p.click('.ar-res .ar-portada button'); await esperar('portada', 'Steam');
  assert.strictEqual(await p.evaluate(() => window.__puesto.url), 'https://img.test/1-g.svg');
  assert(await p.evaluate(() => document.querySelector('.juego[data-id=b] .tapa').style.backgroundImage.includes('img.test')), 'la tarjeta no cambió');
  await foto(p, 'ventana_neon_1400');
  await p.click('.ar-dlg [data-a=cerrar]');
  await p.waitForSelector('.ar-dlg', { state: 'detached', timeout: 4000 });
  console.log('buscar: sin resultados, error, sin internet y elegir');

  // Nombre con HTML: se ve como texto.
  await abrirJuego(p, 'd'); await p.click('#ptCambiar'); await p.click('.ar-buscar form button'); await p.waitForSelector('.ar-juego');
  await p.waitForTimeout(500);
  assert.strictEqual(await p.evaluate(() => window.__xss), undefined, 'se ejecutó HTML del nombre');
  await p.context().close();
  console.log('nombre con <img onerror>: no se ejecuta');

  if (capturas) for (const tema of ['neon', 'pop', 'suave']) for (const ancho of [1000, 1400]) {
    p = await abrir(nav, errores, { tema, ancho });
    await foto(p, `inicio_${tema}_${ancho}`);
    await abrirJuego(p, 'a'); await foto(p, `juego_${tema}_${ancho}`);
    await p.click('#ptCambiar'); await p.click('.ar-buscar form button'); await foto(p, `ventana_${tema}_${ancho}`);
    await p.context().close();
  }

  assert.deepStrictEqual(errores, [], errores.join('\n'));
  await nav.close();
  console.log('TODO BIEN');
})().catch(e => { console.error(e); process.exit(1); });
