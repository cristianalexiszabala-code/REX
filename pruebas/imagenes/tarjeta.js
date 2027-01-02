// La tarjeta «Traducir las imágenes del juego» con Tauri simulado. Uso: node pruebas/imagenes/tarjeta.js [carpeta-para-capturas] [muestras]
// «muestras» = carpeta con antes1.png, despues1.png, antes2.png… para que las capturas muestren imágenes de verdad.
const { chromium } = require('playwright');
const path = require('path'), assert = require('assert'), fs = require('fs');
const URL_ = 'file://' + path.resolve(__dirname, '../../ui/index.html');
const [capturas, muestras] = process.argv.slice(2);
const PNG = 'data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg==';
const datos = n => muestras && fs.existsSync(path.join(muestras, n)) ? 'data:image/png;base64,' + fs.readFileSync(path.join(muestras, n)).toString('base64') : PNG;

async function abrir(nav, errores, { ancho = 1280, tema = 'neon', motor = 'renpy' } = {}) {
  const ctx = await nav.newContext({ viewport: { width: ancho, height: 900 }, userAgent: 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) Edg/140' });
  const img = [1, 2, 3].map(i => [datos(`antes${i}.png`), datos(`despues${i}.png`)]);
  await ctx.addInitScript(({ tema, motor, img }) => {
    localStorage.setItem('rex-idioma-elegido', '1'); localStorage.setItem('rex.linux.avisoVisto', '1');
    localStorage.setItem('rex.tutorial', '{"pc":1,"cel":1,"que":1}'); sessionStorage.setItem('rex-saludo', '1');
    localStorage.setItem('rex-pref', JSON.stringify({ tema }));
    const juego = { id: 'a', nombre: 'Moonlit Inn', motor: "Ren'Py", carpeta: 'C:\\j\\a', exe: 'C:\\j\\a\\g.exe', ultima_vez: 300, minutos_jugados: 10, favorito: false, portada: '', tecnologias: [], acelerador: 'normal', ficha: null };
    const B = (texto, traduccion) => ({ texto, traduccion, caja: { x: 0, y: 0, w: 1, h: 1 }, renglones: [] });
    const filas = [
      { clave: 'images/gui/title menu.png', bloques: [B('New Game', 'Partida nueva'), B('Continue', 'Continuar'), B('Options', 'Opciones')], usar: true, dudosa: false, puesta: false },
      { clave: 'images/signs/inn.png', bloques: [B('Rooms for rent', 'Se alquilan habitaciones')], usar: true, dudosa: false, puesta: false },
      { clave: 'images/bg/market.jpg', bloques: [B('Fresh fish', 'Pescado fresco')], usar: false, dudosa: true, puesta: false },
    ];
    const E = window.__img = { v: { motor, total: motor === 'directx' ? 0 : 800, leidas: 0, con_texto: 0, traducibles: 0, puestas: 0, lector: false, origen: '', destino: '', trabajando: false, por_leer: false, falta_dll: false, no: null }, llamadas: [] };
    const oyentes = {};
    window.__emitir = (n, payload) => oyentes[n]?.({ payload });
    const R = {
      biblioteca_listar: () => [juego],
      pantalla_estado: () => ({ disponible: true, encendido: false, lectores: ['en', 'es'] }),
      imagenes_ver: () => JSON.parse(JSON.stringify(E.v)),
      imagenes_buscar: () => { E.v.trabajando = true; },
      imagenes_parar: () => { E.v.trabajando = false; setTimeout(() => window.__emitir('imagenes', { carpeta: juego.carpeta, fase: 'parada' })); },
      imagenes_lista: a => JSON.parse(JSON.stringify({ total: filas.length, filas: filas.slice(a.desde, a.desde + a.cuantas) })),
      imagenes_muestra: a => img[filas.findIndex(f => f.clave === a.clave)][a.traducida ? 1 : 0],
      imagenes_cambiar: a => { const f = filas.find(f => f.clave === a.clave); f.usar = a.usar; f.bloques.forEach((b, i) => (b.traduccion = a.traducciones[i])); E.v.traducibles = filas.filter(f => f.usar).length; return JSON.parse(JSON.stringify(f)); },
      imagenes_poner: () => { E.v.puestas = E.v.traducibles; return E.v.puestas; },
      imagenes_quitar: () => { E.v.puestas = 0; },
    };
    window.__TAURI__ = { core: { invoke: async (c, a) => { if (R[c]) { E.llamadas.push([c, a]); return R[c](a); } throw 'sin simular'; } }, event: { listen: async (n, f) => { oyentes[n] = f; return () => {}; } } };
    window.__fin = () => { Object.assign(E.v, { trabajando: false, leidas: 800, con_texto: 3, traducibles: 2, lector: true, origen: 'en', destino: 'es' }); window.__emitir('imagenes', { carpeta: juego.carpeta, fase: 'lista' }); };
  }, { tema, motor, img });
  const p = await ctx.newPage();
  p.on('pageerror', e => errores.push(String(e)));
  p.on('console', m => m.type() === 'error' && !/ERR_FILE_NOT_FOUND|Failed to load resource|sin simular/.test(m.text()) && errores.push(m.text()));
  await p.goto(URL_); await p.waitForTimeout(900);
  // Pasa el comienzo de 3 pasos.
  const apodo = p.locator('.rxp-capa input[placeholder*=apodo], .rxp-capa #rx3p-nom');
  if (await apodo.count()) await apodo.first().fill('Prueba');
  for (let i = 0; i < 6 && await p.locator('.rxp-capa .rxp-btn').count(); i++) {
    await p.evaluate(() => { const c = document.querySelector('.rxp-capa'); c?.querySelector('[data-meta][aria-pressed="false"]') && !c.querySelector('[data-meta][aria-pressed="true"]') && c.querySelector('[data-meta]').click(); });
    await p.evaluate(() => { const c = document.querySelector('.rxp-capa'); (c?.querySelector('.rx3p-pie .rxp-btn') || c?.querySelector('.rxp-btn'))?.click(); });
    await p.waitForTimeout(500);
  }
  await p.keyboard.press('Escape'); await p.waitForTimeout(1500);
  await p.evaluate(() => { window.RexRecorrido?.cerrar?.(); ir('traducir'); });
  await p.waitForSelector('#riTarjeta');
  await p.waitForTimeout(500);
  return p;
}

// El selector puede estar escondido (la guía lo plega): se cambia como lo haría la app.
const elegir = (p, c = 'C:\\j\\a') => p.evaluate(c => { llenarJuegosTr(); const s = document.getElementById('trJuego'); s.value = c; s.dispatchEvent(new Event('change')); }, c);

(async () => {
  const nav = await chromium.launch(), errores = [];
  for (const [ancho, tema] of [[1280, 'neon'], [900, 'neon'], [1280, 'suave']]) {
    const p = await abrir(nav, errores, { ancho, tema });
    const t = p.locator('#riTarjeta');
    const foto = async n => { if (capturas) { await p.setViewportSize({ width: ancho, height: 1900 }); await t.evaluate(e => e.scrollIntoView()); await p.waitForTimeout(500); await t.screenshot({ path: path.join(capturas, `${n}-${ancho}-${tema === 'neon' ? 'oscuro' : 'claro'}.png`), style: '[class*=mascota],[id*=mascota],[class*=barra-sup],header,.nav-sup{visibility:hidden!important}' }); await p.setViewportSize({ width: ancho, height: 900 }); } };
    const boton = n => t.locator(`[data-q="${n}"]`);
    assert(await p.evaluate(() => document.getElementById('rpTarjeta').nextElementSibling.id === 'riTarjeta'), 'no quedó debajo de la de pantalla');
    await elegir(p, '');
    await p.waitForFunction(() => document.getElementById('riTarjeta').textContent.includes('Elige arriba el juego'));
    await elegir(p);
    await boton('buscar').waitFor();
    await foto('1-sin-buscar');
    // sin clave no empieza
    await p.evaluate(() => { window.__falta = window.faltaClave; window.faltaClave = () => false; });
    await boton('buscar').click();
    const c = await p.evaluate(() => __img.llamadas.find(x => x[0] === 'imagenes_buscar')[1]);
    assert.deepStrictEqual([c.carpeta, c.nombre, c.origen, c.destino, typeof c.cfg.tipo], ['C:\\j\\a', 'Moonlit Inn', 'en', 'es', 'string']);
    await p.evaluate(() => __emitir('imagenes', { carpeta: 'C:\\j\\a', fase: 'trabajando', hechas: 120, total: 800, con_texto: 34 }));
    assert((await t.textContent()).includes('120 de 800 imágenes · 34 con texto'));
    await foto('2-buscando');
    await p.evaluate(() => __fin());
    await t.locator('.ri-una').nth(2).waitFor();
    await t.locator('.ri-una').nth(2).scrollIntoViewIfNeeded();
    await p.waitForFunction(() => [...document.querySelectorAll('#riTarjeta .ri-ver img')].every(i => i.src.startsWith('data:')));
    assert((await boton('poner').textContent()).includes('Poner 2 imágenes'));
    assert((await t.locator('.ri-una').nth(2).textContent()).includes('Mírala antes de usarla'));
    await foto('3-galeria');
    await t.locator('.ri-una').nth(2).locator('[data-usar]').click();
    await p.waitForFunction(() => document.querySelector('#riTarjeta [data-q="poner"]').textContent.includes('3'));
    await t.locator('textarea').first().fill('Nueva partida'); await t.locator('textarea').first().blur();
    await p.waitForFunction(() => __img.llamadas.some(x => x[0] === 'imagenes_cambiar' && x[1].traducciones[0] === 'Nueva partida'));
    await t.locator('.ri-ver').first().click();
    assert(await p.locator('.ri-grande').isVisible()); await p.keyboard.press('Escape'); assert(!await p.locator('.ri-grande').count());
    await p.evaluate(() => { window.RexDialogo.juegoCerrado = async () => true; });
    await boton('poner').click();
    await boton('quitar').waitFor();
    assert(!await boton('poner').count());
    assert((await t.textContent()).includes('El juego tiene 3 imágenes traducidas.'));
    await foto('4-puestas');
    await boton('quitar').click();
    await boton('poner').waitFor();
    assert(await p.evaluate(() => document.getElementById('riTarjeta').scrollWidth <= document.getElementById('riTarjeta').clientWidth), 'se sale de ancho');
    await p.context().close();
  }
  // DirectX sin imágenes vistas todavía
  const p = await abrir(nav, errores, { motor: 'directx' });
  await elegir(p);
  await p.locator('#riTarjeta [data-q="texturas"]').waitFor();
  assert((await p.locator('#riTarjeta').textContent()).includes('juega unos minutos y vuelve'));
  await p.locator('#riTarjeta [data-q="texturas"]').click();
  await p.waitForTimeout(700);
  assert.deepStrictEqual(errores, []);
  await nav.close(); console.log('OK');
})().catch(e => { console.error(e.message || e); process.exit(1); });
