// Las dos bibliotecas del celular («Mis juegos» y consolas) sin teléfono: se simula Tauri.
//   node pruebas/biblioteca_movil/probar.js [carpeta_para_capturas]
// Sale con error si algo no cumple.
const { chromium } = require('playwright');
const http = require('http'), fs = require('fs'), path = require('path');
const raiz = path.join(__dirname, '../../android/movil'), capturas = process.argv[2];
const mime = { js: 'text/javascript', css: 'text/css', html: 'text/html', jpg: 'image/jpeg', png: 'image/png' };
const srv = http.createServer((q, r) => {
  let f = path.join(raiz, decodeURIComponent(q.url.split('?')[0])); if (f.endsWith('/')) f += 'index.html';
  fs.readFile(f, (e, d) => { r.writeHead(e ? 404 : 200, { 'content-type': mime[f.split('.').pop()] || 'text/plain' }); r.end(d || ''); });
}).listen(0);
let fallos = 0;
const comprobar = (ok, que) => { if (!ok) { fallos++; console.log('  FALLA:', que); } };

const NOMBRES = ['La leyenda del bosque encantado', 'Academia Estelar', 'Cazadores de Dragones', 'Verano en la costa', 'Torre sin fin', 'Cartas de otoño', 'El último mago'];
const MOTORES = ['rpgmaker-mz', 'renpy', 'kirikiri', 'alicesoft', 'tyrano', 'html', 'unity', 'rpgmaker-2k'];
const juegos = (n, jugados) => Array.from({ length: n }, (_, i) => ({ id: 'j' + i, nombre: NOMBRES[i % NOMBRES.length] + (i >= NOMBRES.length ? ' ' + i : ''), motor: MOTORES[i % MOTORES.length], bytes: 3e8 + i * 7e7, agregado: 1000 + i, ultima_vez: i < jugados ? 5000 + i : null, forma: ['cuadrada', 'alta', ''][i % 3] }));
const PS = [['ps2', 'FIFA 14'], ['ps2', 'Dragon Ball Z Budokai Tenkaichi 3'], ['ps2', 'Carreras de medianoche'], ['ps2', 'Pro Evolution Soccer 6'], ['ps2', 'Aventura sin portada'],
  ['psp', 'FIFA 13'], ['psp', 'Dragon Ball Z Shin Budokai'], ['psp', 'Cazadores'], ['ps1', 'Final Bout'], ['ps1', 'Winning Eleven'], ['ps1', 'Mazmorra'], ['ps3', 'Raging Blast 2'], ['zip', 'paquete'], ['', 'disco raro']]
  .map(([consola, titulo], i) => ({ uri: 'u' + i, nombre: titulo + (consola === 'zip' ? '.zip' : '.iso'), titulo, bytes: 7e8 + i * 1e8, consola, serie: '', archivos: [] }));
// Uno en varios archivos en la carpeta de la persona (.cue + .bin) y otro con copia de REX.
Object.assign(PS[10], { uri: 'content://x/Mazmorra.cue', nombre: 'Mazmorra.cue', archivos: [{ nombre: 'Mazmorra.cue', uri: 'content://x/Mazmorra.cue' }, { nombre: 'Mazmorra.bin', uri: 'content://x/Mazmorra.bin' }] });
Object.assign(PS[8], { uri: 'file:///rex/Final%20Bout.iso' });

async function abrirPagina(b, w, h, { lista = [], ps = false, tema = '' } = {}) {
  const p = await b.newPage({ viewport: { width: w, height: h }, deviceScaleFactor: capturas ? 2 : 1, userAgent: 'Mozilla/5.0 (Linux; Android 11; Mobile)' });
  const errores = []; p.on('pageerror', e => errores.push(e.stack));
  await p.addInitScript(([lista, PS, tema]) => {
    if (window.top !== window) return; // el marco del juego
    localStorage.setItem('rex.tutorial', '1'); localStorage.setItem('rex.idioma-elegido', '1');
    if (tema) localStorage.setItem('rex.movil.diseno', JSON.stringify({ fondo: tema, manual: true }));
    const pinta = (w, h, t) => { const c = document.createElement('canvas'); c.width = w; c.height = h; const x = c.getContext('2d'), g = x.createLinearGradient(0, 0, w, h);
      g.addColorStop(0, `hsl(${t} 70% 55%)`); g.addColorStop(1, `hsl(${t + 90} 70% 25%)`); x.fillStyle = g; x.fillRect(0, 0, w, h);
      x.fillStyle = '#fff'; x.beginPath(); x.arc(w / 2, h * .4, w * .24, 0, 7); x.fill(); x.fillRect(w * .15, h * .75, w * .7, h * .09); return c.toDataURL('image/webp', .8); };
    lista.forEach((j, i) => { if (j.forma) j.portada = pinta(j.forma === 'alta' ? 270 : 256, j.forma === 'alta' ? 384 : 256, i * 67 + 20); else localStorage.setItem('rex.ico.' + j.id, '1'); });
    const portadas = {}; PS.forEach((j, i) => { if (i % 3 !== 2 && j.consola && j.consola !== 'zip' && i !== 4) portadas[j.nombre] = pinta(i % 3 ? 256 : 270, i % 3 ? 256 : 384, i * 47); });
    if (!localStorage.getItem('rex.play.portada')) localStorage.setItem('rex.play.portada', JSON.stringify(portadas));
    window.LLAMADAS = [];
    window.__TAURI__ = { core: { invoke: async (c, a) => {
      window.LLAMADAS.push([c, a]);
      const F = window.FALSO || {};
      if (F[c] !== undefined) { if (F[c]?.error) throw F[c].error; return F[c]; }
      if (c === 'juego_partidas') return { sabe: true, cuantas: 3 };
      if (c === 'juego_borrar') return a.partidas ? 0 : 3;
      if (c === 'juego_devolver') return 2;
      if (c === 'juego_importar') return { id: 'nuevo', nombre: 'Nuevo', motor: 'html', bytes: 5e6 };
      if (c === 'guardadas_borrar') return 2;
      if (c === 'juegos_lista') return lista;
      if (c === 'play_estado') return { juegos: 'Juegos', psp: '', ps2: '' };
      if (c === 'play_guardada' || c === 'play_lista') return PS;
      if (c === 'juego_icono') throw 'no';
      if (c === 'juego_abrir') return 'http://127.0.0.1:9/juego.html';
      if (c === 'ps1_estado') return { sirve: true };
      if (/lista|opciones/.test(c)) return [];
      return null;
    } }, event: { listen: async () => () => {} } };
  }, [lista, ps ? PS : [], tema]);
  await p.goto('http://localhost:' + srv.address().port + '/');
  await p.waitForTimeout(600);
  await p.evaluate(() => { window.REX.entrarLocal?.(); window.REX.ir('telefono'); document.querySelectorAll('dialog[open]').forEach(d => d.close()); });
  await p.waitForTimeout(500);
  return { p, errores };
}
const cerrar = p => p.evaluate(() => document.querySelectorAll('dialog[open]').forEach(d => d.close()));
async function foto(p, nombre, sel) {
  if (!capturas) return;
  await p.evaluate(s => { document.querySelector(s).scrollIntoView(); document.activeElement?.blur(); }, sel);
  await p.waitForTimeout(500);
  await p.screenshot({ path: path.join(capturas, nombre + '.png') });
}
/** Encimadas, fuera de la pantalla y botones chicos. */
const medir = (p, cajas) => p.evaluate(s => {
  const v = document.querySelector('.vista.activa'), r = [...v.querySelectorAll(s)].map(e => { e.style.contentVisibility = 'visible'; return e; }).map(e => e.getBoundingClientRect());
  return { encimadas: r.some((a, i) => r.some((b, k) => k > i && a.left < b.right - 1 && b.left < a.right - 1 && a.top < b.bottom - 1 && b.top < a.bottom - 1)),
    desborde: v.scrollWidth > v.clientWidth + 1 || document.documentElement.scrollWidth > innerWidth + 1 || r.some(a => a.right > innerWidth + 1),
    chicos: [...v.querySelectorAll('#locales .jugar')].some(e => { const b = e.getBoundingClientRect(); return b.width < 43.5 || b.height < 43.5; }) };
}, cajas);

/** Borrar, quitar de la lista, cambiar el nombre y mantener pulsado. */
async function administrar(b) {
  console.log('Borrar y administrar');
  const BORRAN = ['juego_borrar', 'play_borrar_archivos', 'play_borrar_juego', 'play_borrar_zip'];
  const llamadas = p => p.evaluate(() => window.LLAMADAS);
  const borrados = async p => (await llamadas(p)).filter(([c, a]) => BORRAN.includes(c) || (c === 'guardadas_borrar' && !a.contar));
  const esperar = p => p.waitForTimeout(300);
  const texto = p => p.evaluate(() => document.body.textContent);
  const hoja = 'dialog[open]:last-of-type';
  const falso = (p, o) => p.evaluate(o => { window.FALSO = o; window.LLAMADAS = []; }, o);

  // RPG
  let { p, errores } = await abrirPagina(b, 360, 740, { lista: juegos(3, 1) });
  const pedir = async () => { await p.click('#locales .local[data-id="j1"]', { button: 'right' }); await p.click(`${hoja} [data-a="borrar"]`); await esperar(p); };
  await falso(p, {}); await pedir();
  comprobar((await texto(p)).includes('Borrar también mis 3 partidas'), 'casilla de partidas');
  comprobar(await p.evaluate(() => document.activeElement.textContent === 'Cancelar'), 'foco en Cancelar');
  await p.click(`${hoja} [data-a="cerrar"]`); await esperar(p);
  comprobar(!(await borrados(p)).length, 'cancelar no borra');
  for (const marcada of [false, true]) {
    await falso(p, {}); await pedir();
    if (marcada) await p.check(`${hoja} input[type="checkbox"]`);
    await p.click(`${hoja} [data-a="si"]`); await esperar(p);
    const l = await borrados(p);
    comprobar(l.length === 1 && l[0][1].id === 'j1' && l[0][1].partidas === marcada, 'juego_borrar partidas=' + marcada + ' ' + JSON.stringify(l));
    comprobar((await texto(p)).includes(marcada ? 'Borrado: liberaste' : 'Tus 3 partidas quedan guardadas.'), 'aviso tras borrar');
  }
  await falso(p, { juego_partidas: { sabe: false, cuantas: 0 } }); await pedir();
  comprobar((await texto(p)).includes('no puede guardar una copia') && !(await p.$(`${hoja} input`)), 'motor sin partidas');
  await p.click(`${hoja} [data-a="cerrar"]`);
  await falso(p, {}); await p.evaluate(() => window.REX.importar('x.zip')); await esperar(p);
  comprobar((await llamadas(p)).some(([c, a]) => c === 'juego_devolver' && a.id === 'nuevo') && (await texto(p)).includes('Te devolví tus 2 partidas'), 'devolver tras importar');
  await falso(p, { juego_devolver: { error: 'no' } }); await p.evaluate(() => window.REX.importar('x.zip')); await esperar(p);
  comprobar(await p.$eval('#impMsg', e => e.classList.contains('ok')), 'si devolver falla, se importa igual');
  comprobar(!errores.length, errores.join(' | ')); await p.close();

  // Consolas
  ({ p, errores } = await abrirPagina(b, 360, 740, { ps: true }));
  await p.click('#btnPlay'); await p.waitForTimeout(600); await p.click('[data-tab="ps1"]');
  const cajas = () => p.$$eval('#psJuegos .psJuego:not(.psUltimo)', l => l.map(e => +e.dataset.j));
  const opcion = async (i, a) => {
    await p.click(`#psJuegos .psJuego:not(.psUltimo)[data-j="${i}"]`, { button: 'right' }); await esperar(p);
    if (await p.$(`${hoja} .psMas:not([open])`)) await p.click(`${hoja} .psMas summary`);
    await p.click(`${hoja} [data-a="${a}"]`); await esperar(p);
  };
  // quitar y volver a mostrar
  await falso(p, {}); await opcion(9, 'quitar');
  comprobar(JSON.stringify(await cajas()) === '[8,10,12,13]', 'oculto, mismos índices: ' + await cajas());
  comprobar((await p.$eval('[data-tab="ps1"]', e => e.textContent)) === 'PS12', 'la pestaña no cuenta los quitados');
  await p.click('#psOcultos'); await p.click(`${hoja} [data-a="v0"]`); await esperar(p);
  comprobar(JSON.stringify(await cajas()) === '[8,9,10,12,13]' && !(await p.isVisible('#psOcultos')), 'volver a mostrar');
  // nombre
  await opcion(9, 'nombre'); await p.fill(`${hoja} .psNombre`, 'Mi <b>WE'); await p.click(`${hoja} [data-a="guardar"]`); await esperar(p);
  comprobar((await p.$eval('#psJuegos [data-j="9"] b', e => e.textContent)) === 'Mi <b>WE', 'nombre nuevo, escapado');
  await opcion(9, 'nombre'); await p.click(`${hoja} [data-a="original"]`); await esperar(p);
  comprobar((await p.$eval('#psJuegos [data-j="9"] b', e => e.textContent)) === 'Winning Eleven', 'nombre original');
  comprobar(!(await borrados(p)).length, 'quitar y nombrar no borran nada');
  // cancelar
  await falso(p, {}); await opcion(10, 'borrar');
  comprobar((await texto(p)).includes('Mazmorra.bin') && (await texto(p)).includes('No se puede recuperar.'), 'lista de archivos');
  await p.click(`${hoja} [data-a="cerrar"]`); await esperar(p);
  comprobar(!(await borrados(p)).length, 'cancelar no borra (consolas)');
  // si falla, las partidas no se tocan
  for (const error of ['disco lleno', 'ES_PERMISO: no']) {
    await falso(p, { play_borrar_archivos: { error } }); await opcion(10, 'borrar');
    await p.check(`${hoja} input[type="checkbox"]`); await p.click(`${hoja} [data-a="si"]`); await esperar(p);
    const l = await borrados(p);
    comprobar(l.length === 1 && l[0][0] === 'play_borrar_archivos', 'con «' + error + '» no se tocan las partidas');
    if (error.startsWith('ES_')) { comprobar((await texto(p)).includes('Android no deja'), 'hoja de permiso'); await p.click(`${hoja} [data-a="cerrar"]`); }
  }
  // .cue + .bin, con partidas
  await falso(p, {}); await opcion(10, 'borrar'); await p.check(`${hoja} input[type="checkbox"]`); await p.click(`${hoja} [data-a="si"]`); await esperar(p);
  let l = await borrados(p);
  comprobar(l[0]?.[0] === 'play_borrar_archivos' && JSON.stringify(l[0][1].uris) === JSON.stringify(['content://x/Mazmorra.cue', 'content://x/Mazmorra.bin']), 'uris del .cue y .bin ' + JSON.stringify(l[0]));
  comprobar(l[1]?.[0] === 'guardadas_borrar' && l[1][1].juego.consola === 'ps1', 'partidas después del juego');
  // copia de REX, sin casilla
  await p.waitForTimeout(400);
  const i = await p.$$eval('#psJuegos .psJuego', l => +l.find(e => /Final Bout/.test(e.textContent)).dataset.j);
  await falso(p, {}); await opcion(i, 'borrar'); await p.click(`${hoja} [data-a="si"]`); await esperar(p);
  l = await borrados(p);
  comprobar(l.length === 1 && l[0][0] === 'play_borrar_juego', 'copia de REX: play_borrar_juego y partidas intactas ' + JSON.stringify(l));
  // zip
  await p.waitForTimeout(400);
  const z = await p.$$eval('#psJuegos .psJuego', l => +l.find(e => /Toca para abrir/.test(e.textContent)).dataset.j);
  await falso(p, {}); await opcion(z, 'borrar'); await p.click(`${hoja} [data-a="si"]`); await esperar(p);
  comprobar((await borrados(p))[0]?.[0] === 'play_borrar_zip', 'zip: play_borrar_zip');
  comprobar(!errores.length, errores.join(' | ')); await p.close();
}

(async () => {
  const b = await chromium.launch();
  for (const [w, h] of [[360, 740], [800, 360]]) for (const [n, jugados] of [[0, 0], [1, 1], [2, 0], [2, 1], [30, 4]]) {
    console.log(`RPG ${n} juegos (${jugados} jugados) ${w}x${h}`);
    const { p, errores } = await abrirPagina(b, w, h, { lista: juegos(n, jugados) });
    const m = await medir(p, '#locales > *');
    comprobar(!m.encimadas, 'tarjetas encimadas'); comprobar(!m.desborde, 'desborde horizontal'); comprobar(!m.chicos, '▶ menor de 44 px');
    const ids = await p.$$eval('#locales .local', l => l.map(e => e.dataset.id));
    comprobar(ids.length === n && new Set(ids).size === n, 'cada juego una sola vez');
    comprobar(await p.$$eval('#locales .lcSigue', l => l.length) === (jugados ? 1 : 0), 'tarjeta «Sigue jugando»');
    if (jugados) comprobar(ids[0] === 'j' + (jugados - 1), 'sigue jugando = el último jugado');
    else if (n) comprobar(ids[0] === 'j' + (n - 1), 'orden por agregado');
    if (!n) comprobar(await p.$('#locales .lcVacio'), 'tarjeta vacía');
    else {
      comprobar(await p.$eval('#locales .lcNum', e => e.textContent).then(t => t.startsWith(n + ' · ')), 'cantidad y peso en la píldora');
      comprobar(await p.$$eval('#locales .local', l => l.every(e => e.getAttribute('role') === 'button' && e.hasAttribute('tabindex') && e.querySelector('b') && e.querySelector(`.jugar[data-jugar="${e.dataset.id}"]`))), 'estructura de .local');
      comprobar(await p.$$eval('#locales .ico.alta img', l => l.every(i => i.naturalHeight > i.naturalWidth)), '.alta solo en verticales');
      await p.evaluate(() => { window.LLAMADAS = []; });
      await p.click(`#locales .local[data-id="${ids[ids.length - 1]}"] .jugar`);
      await p.waitForTimeout(200);
      comprobar(await p.evaluate(id => window.LLAMADAS.some(([c, a]) => /abrir|jugar/.test(c) && a?.id === id), ids[ids.length - 1]), '▶ llama a jugar');
      const { p: q } = await abrirPagina(b, w, h, { lista: juegos(n, jugados) });
      await q.click(`#locales .local[data-id="${ids[0]}"] b`);
      comprobar(await q.$('dialog[open] [data-a="borrar"]'), 'tocar la tarjeta abre las opciones');
      await q.close();
    }
    comprobar(!errores.length, errores.join(' | '));
    await p.close();
  }
  for (const [w, h] of [[360, 740], [800, 360]]) {
    console.log(`PlayStation ${w}x${h}`);
    const { p, errores } = await abrirPagina(b, w, h, { lista: juegos(2, 1), ps: true });
    await p.click('#btnPlay'); await p.waitForTimeout(600);
    await p.click('[data-tab="ps2"]');
    const pestanas = await p.$$eval('.psTabs button', l => l.map(e => e.textContent));
    comprobar(JSON.stringify(pestanas) === JSON.stringify(['PS13', 'PSP3', 'PS25', 'PS31', 'PS4']), 'pestañas con cantidad: ' + pestanas);
    const cajas = () => p.$$eval('#psJuegos .psJuego:not(.psUltimo)', l => l.map(e => +e.dataset.j));
    comprobar(JSON.stringify(await cajas()) === JSON.stringify([0, 1, 2, 3, 4, 12, 13]), 'orden e índices de PS2: ' + await cajas());
    comprobar(!(await p.$('.psUltimo')), 'sin «último» antes de jugar');
    comprobar(await p.$$eval('#psJuegos [data-j="12"], #psJuegos [data-j="13"]', l => /Toca para abrir/.test(l[0].textContent) && /De qué consola/.test(l[1].textContent)), 'zip y sin consola');
    const m = await medir(p, '#psJuegos > *');
    comprobar(!m.encimadas, 'cajas encimadas'); comprobar(!m.desborde, 'desborde horizontal');
    await p.click('#psJuegos [data-j="2"]'); await p.waitForTimeout(400);
    comprobar((await p.$eval('dialog[open]', d => d.textContent)).includes(PS[2].titulo), 'caja 3 abre la ficha del juego 3');
    await p.click('dialog[open] [data-a="jugar"]'); await p.waitForTimeout(500); await cerrar(p);
    comprobar(await p.evaluate(() => JSON.parse(localStorage.getItem('rex.play.ultimo'))) === 'u2', 'guarda el último');
    comprobar(await p.$('.psUltimo[data-j="2"]'), '«Último que jugaste»');
    comprobar((await cajas()).includes(2), 'el último sigue en la rejilla');
    await p.click('.psUltimo'); await p.waitForTimeout(400);
    comprobar((await p.$eval('dialog[open]', d => d.textContent)).includes(PS[2].titulo), '«Último» abre la ficha');
    await cerrar(p);
    await p.click('[data-tab="psp"]');
    comprobar(!(await p.$('.psUltimo')), '«último» solo en su pestaña');
    comprobar(!errores.length, errores.join(' | '));
    await p.close();
  }
  await administrar(b);
  if (capturas) {
    fs.mkdirSync(capturas, { recursive: true });
    for (const [nombre, w, h, tema] of [['rpg', 360, 780, ''], ['suave', 360, 780, 'suave'], ['acostado', 800, 360, '']]) {
      const { p } = await abrirPagina(b, w, h, { lista: juegos(7, 1), tema });
      await foto(p, nombre, '#locales'); await p.close();
    }
    for (const c of ['ps2', 'psp', 'ps1']) {
      const { p } = await abrirPagina(b, 360, 780, { ps: true });
      await p.click('#btnPlay'); await p.waitForTimeout(600);
      await p.evaluate(u => localStorage.setItem('rex.play.ultimo', JSON.stringify(u)), PS.find(j => j.consola === c).uri);
      await p.click(`[data-tab="${c}"]`); await cerrar(p);
      await foto(p, c, '.psTabs'); await p.close();
    }
    const { p } = await abrirPagina(b, 360, 740, { lista: juegos(3, 1) });
    await p.click('#locales .local[data-id="j1"] b'); await p.click('dialog[open] [data-a="borrar"]'); await p.waitForTimeout(500);
    await p.screenshot({ path: path.join(capturas, 'borrar_rpg.png') }); await p.close();
    const { p: q } = await abrirPagina(b, 360, 740, { ps: true });
    await q.click('#btnPlay'); await q.waitForTimeout(600); await q.click('[data-tab="ps2"]');
    await q.click('#psJuegos [data-j="0"]'); await q.click('dialog[open] .psMas summary');
    await q.$eval('dialog[open] .psEste', e => e.scrollIntoView({ block: 'center' })); await q.waitForTimeout(400);
    await q.screenshot({ path: path.join(capturas, 'ficha_ps2.png') });
    await q.click('dialog[open] [data-a="borrar"]'); await q.waitForTimeout(500);
    await q.screenshot({ path: path.join(capturas, 'borrar_ps2.png') }); await q.close();
  }
  await b.close(); srv.close();
  console.log(fallos ? `${fallos} fallos` : 'Todo bien');
  process.exit(fallos ? 1 : 0);
})();
