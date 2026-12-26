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

async function abrirPagina(b, w, h, { lista = [], ps = false, tema = '', arte = 0 } = {}) {
  const p = await b.newPage({ viewport: { width: w, height: h }, deviceScaleFactor: capturas ? 2 : 1, userAgent: 'Mozilla/5.0 (Linux; Android 11; Mobile)' });
  const errores = []; p.on('pageerror', e => errores.push(e.stack));
  await p.addInitScript(([lista, PS, tema, arte]) => {
    if (window.top !== window) return; // el marco del juego
    localStorage.setItem('rex.tutorial', '1'); localStorage.setItem('rex.idioma-elegido', '1');
    if (tema) localStorage.setItem('rex.movil.diseno', JSON.stringify({ fondo: tema, manual: true }));
    const pinta = (w, h, t) => { const c = document.createElement('canvas'); c.width = w; c.height = h; const x = c.getContext('2d'), g = x.createLinearGradient(0, 0, w, h);
      g.addColorStop(0, `hsl(${t} 70% 55%)`); g.addColorStop(1, `hsl(${t + 90} 70% 25%)`); x.fillStyle = g; x.fillRect(0, 0, w, h);
      x.fillStyle = '#fff'; x.beginPath(); x.arc(w / 2, h * .4, w * .24, 0, 7); x.fill(); x.fillRect(w * .15, h * .75, w * .7, h * .09); return c.toDataURL('image/webp', .8); };
    lista.forEach((j, i) => { if (j.forma) j.portada = pinta(j.forma === 'alta' ? 270 : 256, j.forma === 'alta' ? 384 : 256, i * 67 + 20); else localStorage.setItem('rex.ico.' + j.id, '1'); });
    const portadas = {}; PS.forEach((j, i) => { if (i % 3 !== 2 && j.consola && j.consola !== 'zip' && i !== 4) portadas[j.nombre] = pinta(i % 3 ? 256 : 270, i % 3 ? 256 : 384, i * 47); });
    if (!localStorage.getItem('rex.play.portada')) localStorage.setItem('rex.play.portada', JSON.stringify(arte ? {} : portadas));
    // Pantallas de título inventadas. `arte`: milisegundos que tarda el Rust simulado en sacarlas.
    const titulo = (w, h, t, nombre) => { const c = document.createElement('canvas'); c.width = w; c.height = h; const x = c.getContext('2d'), g = x.createLinearGradient(0, 0, 0, h);
      g.addColorStop(0, `hsl(${t} 65% 22%)`); g.addColorStop(.65, `hsl(${t + 40} 80% 58%)`); g.addColorStop(.66, `hsl(${t + 150} 40% 22%)`); g.addColorStop(1, '#07050c'); x.fillStyle = g; x.fillRect(0, 0, w, h);
      x.fillStyle = '#ffe9a8'; x.beginPath(); x.arc(w * .7, h * .5, h * .14, 0, 7); x.fill();
      x.fillStyle = '#fff'; x.textAlign = 'center'; x.font = `bold ${h * .12}px serif`; x.fillText(nombre, w / 2, h * .25, w * .9);
      x.font = `${h * .07}px sans-serif`; x.fillText('▶ Nueva partida', w / 2, h * .82); x.fillText('Continuar', w / 2, h * .92); return c.toDataURL('image/png'); };
    const bytes = d => Uint8Array.from(atob(d.split(',')[1]), c => c.charCodeAt(0)).buffer;
    window.ABIERTOS = 0; window.MAXIMO = 0;
    const lento = async (v) => { window.MAXIMO = Math.max(window.MAXIMO, ++window.ABIERTOS); await new Promise(r => setTimeout(r, arte)); window.ABIERTOS--; return v(); };
    window.LLAMADAS = [];
    window.__TAURI__ = { core: { invoke: async (c, a) => {
      window.LLAMADAS.push([c, a]);
      const F = window.FALSO || {};
      if (F[c] !== undefined) { if (F[c]?.error) throw F[c].error; return F[c]; }
      // La copia grande de la ficha, como la guarda arte.rs.
      window.GRANDES = window.GRANDES || {};
      if (c === 'grande_guardar') { if (!a.datos) delete window.GRANDES[a.clave]; else if (a.datos.length > 1200000) throw 'muy grande'; else window.GRANDES[a.clave] = a.datos; return null; }
      if (c === 'grande_leer') { if (!window.GRANDES[a.clave]) throw 'sin copia grande'; return bytes(window.GRANDES[a.clave]); }
      if (c === 'juego_partidas') return { sabe: true, cuantas: 3 };
      if (c === 'juego_borrar') return a.partidas ? 0 : 3;
      if (c === 'juego_devolver') return 2;
      if (c === 'juego_importar') return { id: 'nuevo', nombre: 'Nuevo', motor: 'html', bytes: 5e6 };
      if (c === 'guardadas_borrar') return 2;
      if (c === 'juegos_lista') return JSON.parse(JSON.stringify(lista));
      if (c === 'juego_fondo' || c === 'juego_portada') { const j = lista.find(x => x.id === a.id); if (j) j[c === 'juego_fondo' ? 'fondo' : 'portada'] = a.datos; return null; }
      if (c === 'juego_titulo') { if (!arte || a.id === 'j3') throw 'no trae'; const i = lista.findIndex(x => x.id === a.id); return lento(() => bytes(titulo(816, 624, i * 83 + 200, lista[i].nombre))); }
      if (c === 'imagen_leer') return bytes(titulo(400, 600, 10, 'Mía'));
      if (c === 'plugin:dialog|open') return window.ELEGIDA || null;
      if (c === 'play_arte_lista') return {};
      if (c === 'play_arte') return lento(() => !arte ? { icono: '', fondo: '' } : a.uri === 'u5' ? { icono: titulo(144, 80, 100, 'FIFA 13'), fondo: titulo(480, 272, 100, 'FIFA 13') } : a.uri === 'u6' ? { icono: titulo(144, 80, 20, 'SHIN BUDOKAI'), fondo: '' } : { icono: '', fondo: '' });
      if (c === 'play_estado') return { juegos: 'Juegos', psp: '', ps2: '' };
      if (c === 'play_guardada' || c === 'play_lista') return PS;
      if (c === 'juego_icono') throw 'no';
      if (c === 'juego_abrir') return 'http://127.0.0.1:9/juego.html';
      if (c === 'sinopsis_buscar') { await new Promise(r => setTimeout(r, window.TARDA || 0)); return window.ENCONTRADA || null; }
      if (c === 'sinopsis_guardar') return a.texto ? { texto: a.texto, fuente: 'mia', enlace: '' } : null;
      if (c === 'sinopsis_trozos') return a.textos.map(t => 'CLAVE ' + t);
      if (c === 'sinopsis_traducida') return { ...a.sinopsis, idioma: 'es' };
      if (c === 'ps1_estado') return { sirve: true };
      if (/lista|opciones/.test(c)) return [];
      return null;
    } }, event: { listen: async () => () => {} } };
  }, [lista, ps ? PS : [], tema, arte]);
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

/** Botones «＋ Agregar», y portada y fondo sacados del propio juego. */
async function automatico(b) {
  console.log('Agregar y arte automático');
  const de = (p, c) => p.evaluate(c => window.LLAMADAS.filter(x => x[0] === c).map(x => x[1]), c);
  // la lista se ve antes de que termine el primero
  let { p, errores } = await abrirPagina(b, 360, 740, { lista: juegos(30, 1), arte: 3000 });
  comprobar(await p.$$eval('#locales .local', l => l.length) === 30 && !(await de(p, 'juego_fondo')).length, '30 juegos visibles antes del primer fondo');
  comprobar(!errores.length, errores.join(' | ')); await p.close();

  ({ p, errores } = await abrirPagina(b, 360, 740, { lista: juegos(4, 1).map(j => (j.id === 'j3' ? { ...j, forma: '' } : j)), arte: 60 }));
  await p.waitForTimeout(1500);
  const pedidos = (await de(p, 'juego_titulo')).map(a => a.id).sort();
  comprobar(JSON.stringify(pedidos) === '["j0","j1","j2","j3"]', 'un título por juego: ' + pedidos);
  comprobar(await p.evaluate(() => window.MAXIMO) === 1, 'nunca dos a la vez');
  comprobar((await de(p, 'juego_portada')).length === 0, 'no toca las portadas');
  comprobar((await de(p, 'juego_icono')).every(a => a.id === 'j3'), 'icono solo si no hubo fondo');
  const t = id => p.$eval(`#locales .local[data-id="${id}"]`, e => ({ f: !!e.querySelector('img.lcFondo'), p: !!e.querySelector('.ico img'), t: e.querySelector('.ico').textContent.trim() }));
  comprobar(JSON.stringify(await t('j0')) === '{"f":true,"p":true,"t":""}', 'portada cuadrada sobre el fondo');
  comprobar(JSON.stringify(await t('j2')) === '{"f":true,"p":false,"t":""}', 'solo fondo, sin letras');
  comprobar((await t('j3')).t.length === 2, 'sin título ni portada: letras');
  if (capturas) await foto(p, 'auto_rpg', '#locales');
  await p.evaluate(() => window.REX.recargar()); await p.waitForTimeout(400);
  comprobar((await de(p, 'juego_titulo')).length === 4, 'no se vuelve a pedir');
  // la portada puesta a mano gana
  await p.evaluate(() => { window.ELEGIDA = 'yo.png'; });
  await p.click('#locales .local[data-id="j2"] b'); await p.click('dialog[open] [data-a="portada"]'); await p.waitForTimeout(500);
  comprobar((await t('j2')).p && (await t('j2')).f, 'portada a mano sobre el fondo');
  await p.click('#locales .local[data-id="j2"] b'); await p.click('dialog[open] [data-a="sinfondo"]'); await p.waitForTimeout(500);
  comprobar(!(await t('j2')).f && (await de(p, 'juego_titulo')).length === 4, 'quitar fondo no lo trae de vuelta');
  await p.evaluate(() => { window.ELEGIDA = null; window.LLAMADAS = []; });
  await p.click('#locales .lcMas'); await p.click('#locales .lcNueva'); await p.waitForTimeout(300);
  comprobar((await de(p, 'plugin:dialog|open')).length === 2, 'los dos ＋ abren el selector');
  comprobar(!errores.length, errores.join(' | ')); await p.close();

  ({ p, errores } = await abrirPagina(b, 360, 740, { ps: true, arte: 60 }));
  await p.click('#btnPlay'); await p.waitForTimeout(600); await p.click('[data-tab="ps2"]'); await p.waitForTimeout(400);
  comprobar(!(await de(p, 'play_arte')).length, 'PS1 y PS2 no piden');
  comprobar((await p.$eval('#psTit b', e => e.textContent)) === 'Mis juegos de PS2 · 5', 'título con cantidad');
  await p.click('[data-tab="psp"]'); await p.waitForTimeout(900);
  comprobar(JSON.stringify((await de(p, 'play_arte')).map(a => a.uri)) === '["u5","u6","u7"]', 'PSP pide los tres, una vez');
  comprobar(await p.evaluate(() => window.MAXIMO) === 1, 'PSP de uno en uno');
  comprobar((await de(p, 'play_arte_guardar')).map(a => [a.clave, !!a.icono, !!a.fondo].join()).join(' ') === 'FIFA 13.iso,true,true Dragon Ball Z Shin Budokai.iso,true,false Cazadores.iso,false,false', 'lo que guarda');
  const c = i => p.$eval(`#psJuegos .psJuego:not(.psUltimo)[data-j="${i}"] .ico`, e => [!!e.querySelector('.psFondo'), !!e.querySelector('.psIcono'), !!e.querySelector('.psLetras'), e.classList.contains('gen'), !!e.querySelector('i')].map(Number).join(''));
  comprobar(await c(5) === '11000' && await c(6) === '01010' && (await c(7)).startsWith('00'), 'cajas: ' + [await c(5), await c(6), await c(7)]);
  if (capturas) await foto(p, 'auto_psp', '.psTabs');
  await p.click('#psJuegos [data-j="6"]'); await p.waitForTimeout(400);
  comprobar(await p.$('dialog[open] .psCabeza img'), 'la ficha usa el icono');
  await cerrar(p);
  for (const sel of ['#psTit [data-ps="abrir"]', '.psNueva']) {
    await p.click(sel); await p.waitForTimeout(300);
    comprobar((await p.$eval('dialog[open]', d => d.textContent)).includes('Escoge tu juego'), sel + ' abre el selector'); await cerrar(p); await p.waitForTimeout(200);
  }
  await p.click('[data-tab="ps4"]');
  comprobar(!(await p.$('.psNueva')) && !(await p.isVisible('#psTit')), 'PS4 sin agregar');
  comprobar(!errores.length, errores.join(' | ')); await p.close();
}

const LARGA = 'En un reino olvidado, una joven aprendiz de cartógrafa descubre un mapa que se dibuja solo. Para saber quién lo escribe tendrá que cruzar el bosque, las ciudades flotantes y la torre donde empezó todo, con un gato que habla y una brújula rota. '.repeat(2).trim();

/** Imágenes con aspecto de arte de juego: un paisaje apaisado y un personaje en vertical. */
const pintarArte = p => p.evaluate(() => {
  const lienzo = (w, h) => { const c = document.createElement('canvas'); c.width = w; c.height = h; return [c, c.getContext('2d')]; };
  const forma = (x, color, puntos) => { x.fillStyle = color; x.beginPath(); puntos.forEach(([a, b], i) => (i ? x.lineTo(a, b) : x.moveTo(a, b))); x.fill(); };
  const redondo = (x, color, cx, cy, rx, ry = rx) => { x.fillStyle = color; x.beginPath(); x.ellipse(cx, cy, rx, ry, 0, 0, 7); x.fill(); };
  function paisaje(W) {
    const [c, x] = lienzo(W, W * 9 / 16); x.scale(W / 1600, W / 1600);
    const g = x.createLinearGradient(0, 0, 0, 900); g.addColorStop(0, '#1b1650'); g.addColorStop(.45, '#8a3f8f'); g.addColorStop(.7, '#ff9a5c'); x.fillStyle = g; x.fillRect(0, 0, 1600, 900);
    for (let i = 0; i < 90; i++) redondo(x, 'rgba(255,255,255,.7)', (i * 397) % 1600, (i * 131) % 320, 1 + i % 3);
    redondo(x, '#ffe2a0', 1120, 500, 110);
    forma(x, '#4b2a63', [[0, 640], [260, 360], [470, 590], [760, 300], [1100, 620], [1350, 420], [1600, 610], [1600, 900], [0, 900]]);
    forma(x, '#2a1a45', [[0, 720], [300, 560], [620, 700], [980, 540], [1280, 690], [1600, 580], [1600, 900], [0, 900]]);
    x.fillStyle = '#150d29'; [[240, 130], [300, 210], [380, 150]].forEach(([a, h]) => { x.fillRect(a, 600 - h, 58, h + 60); forma(x, '#150d29', [[a - 10, 600 - h], [a + 29, 520 - h], [a + 68, 600 - h]]); x.fillStyle = '#ffd36b'; x.fillRect(a + 22, 630 - h, 14, 24); x.fillStyle = '#150d29'; });
    for (let i = 0; i < 46; i++) { const a = i * 36 + (i % 3) * 9, b = 790 + (i * 53) % 60; forma(x, '#0d1a22', [[a - 34, b + 80], [a, b - 70 - i % 5 * 12], [a + 34, b + 80]]); }
    x.textAlign = 'center'; x.font = 'bold 110px serif'; x.lineWidth = 12; x.strokeStyle = '#3a1550'; x.strokeText('El Bosque Encantado', 800, 170); x.fillStyle = '#fff1c4'; x.fillText('El Bosque Encantado', 800, 170);
    return c.toDataURL('image/webp', .86);
  }
  function personaje(H) {
    const [c, x] = lienzo(H * 2 / 3, H); x.scale(H / 900, H / 900);
    const g = x.createLinearGradient(0, 0, 600, 900); g.addColorStop(0, '#123d5c'); g.addColorStop(1, '#2bb6a4'); x.fillStyle = g; x.fillRect(0, 0, 600, 900);
    for (let i = 0; i < 14; i++) forma(x, 'rgba(255,255,255,.08)', [[300, 330], [i * 110 - 450, 900], [i * 110 - 400, 900]]);
    redondo(x, '#e0487a', 300, 330, 190, 230); forma(x, '#e0487a', [[110, 330], [70, 720], [230, 560]]); forma(x, '#e0487a', [[490, 330], [540, 700], [370, 560]]);
    forma(x, '#2c2350', [[120, 900], [180, 590], [300, 540], [420, 590], [480, 900]]); forma(x, '#f4e3c1', [[245, 570], [300, 690], [355, 570]]);
    x.fillStyle = '#f7c9a8'; x.fillRect(268, 450, 64, 110); redondo(x, '#ffd9bd', 300, 350, 130, 155);
    for (const a of [245, 355]) { redondo(x, '#fff', a, 370, 34, 26); redondo(x, '#2f7bd0', a, 372, 19, 23); redondo(x, '#0b1a33', a, 374, 9, 12); redondo(x, '#fff', a + 7, 362, 7); }
    forma(x, '#c23566', [[170, 300], [210, 185], [330, 150], [430, 230], [440, 330], [370, 250], [340, 320], [300, 245], [250, 330], [235, 260]]);
    x.strokeStyle = '#a4485a'; x.lineWidth = 6; x.beginPath(); x.arc(300, 435, 26, .3, 2.8); x.stroke();
    forma(x, '#ffd34d', [[470, 120], [488, 165], [535, 170], [498, 200], [510, 248], [470, 222], [430, 248], [442, 200], [405, 170], [452, 165]]);
    x.textAlign = 'center'; x.font = 'bold 74px serif'; x.lineWidth = 9; x.strokeStyle = '#101c33'; x.strokeText('LUNA', 300, 840); x.fillStyle = '#fff'; x.fillText('LUNA', 300, 840);
    return c.toDataURL('image/webp', .86);
  }
  return { fondo: paisaje(384), portada: personaje(384), fondoG: paisaje(1600), portadaG: personaje(1200) };
});

/** El banner grande de la ficha y la imagen entera al tocarlo. */
async function banners(b) {
  console.log('Banner de la ficha');
  const pintor = await b.newPage(), A = await pintarArte(pintor); await pintor.close();
  const lista = () => [['El bosque encantado', A.fondo, A.portada], ['Solo portada', null, A.portada], ['Sin imagen', null, null], ['Juego de antes', A.fondo, null]]
    .map(([nombre, fondo, portada], i) => ({ id: 'j' + i, nombre, motor: 'rpgmaker-mz', bytes: 4e8, agregado: 1000 + i, fondo, portada, forma: '' }));
  const hoja = 'dialog.hoja[open]', visor = 'dialog.verImagen[open]';
  const ancho = (p, sel) => p.$$eval(sel, l => l.map(e => e.naturalWidth));
  const abrir = async (p, id) => { await cerrar(p); await p.waitForTimeout(150); await p.click(`#locales .local[data-id="${id}"] b`); await p.waitForTimeout(600); };
  for (const [donde, w, h] of [['360x780', 360, 780], ['360x640', 360, 640], ['acostado', 800, 360]]) {
    const { p, errores } = await abrirPagina(b, w, h, { lista: lista() });
    await p.evaluate(A => { window.GRANDES = { 'j:j0:f': A.fondoG, 'j:j0:p': A.portadaG, 'j:j1:p': A.portadaG }; }, A);
    const foto = async n => { if (capturas) { fs.mkdirSync(capturas, { recursive: true }); await p.waitForTimeout(400); await p.screenshot({ path: path.join(capturas, `${n}_${donde}.png`) }); } };
    const jugarALaVista = async que => comprobar(await p.$eval(`${hoja} [data-a="jugar"]`, e => e.getBoundingClientRect().bottom <= innerHeight), `«Jugar» sin bajar (${que}, ${donde})`);
    await abrir(p, 'j0');
    comprobar((await ancho(p, `${hoja} .fcCabeza img[data-g="f"]`))[0] === 1600 && (await ancho(p, `${hoja} .fcCabeza img[data-g="p"]`))[0] === 800, 'llegan las grandes ' + donde);
    comprobar(await p.$eval(`${hoja} .fcCabeza`, e => e.offsetHeight) === (w > h ? 150 : 200), 'alto del banner ' + donde);
    await jugarALaVista('con fondo'); await foto('con_fondo');
    await p.click(`${hoja} .fcVer`); await p.waitForTimeout(300);
    comprobar((await ancho(p, `${visor} img`))[0] === 1600, 'el visor enseña la grande');
    comprobar(await p.$eval(`${visor} img`, e => getComputedStyle(e).objectFit === 'contain' && e.getBoundingClientRect().width <= innerWidth), 'completa');
    await foto('ver_fondo');
    await p.click(`${visor} .viZona`); await p.waitForTimeout(200);
    comprobar(await p.$eval(`${visor} .viZona`, e => e.scrollWidth > e.clientWidth * 1.5), 'ampliada y se arrastra');
    await foto('ver_ampliada');
    await p.click(`${visor} .viZona`); await p.waitForTimeout(100);
    comprobar(await p.$eval(`${visor} .viZona`, e => !e.classList.contains('ampliada') && e.scrollWidth <= e.clientWidth + 1), 'vuelve a completa');
    await p.click(`${visor} [data-ver="p"]`); await p.waitForTimeout(200);
    comprobar((await ancho(p, `${visor} img`))[0] === 800, 'botón «Portada»');
    await foto('ver_portada');
    await p.click(`${visor} .viCerrar`); await p.waitForTimeout(200);
    comprobar(!(await p.$('dialog.verImagen')) && !!(await p.$(hoja)), 'cerrar vuelve a la ficha');
    await p.click(`${hoja} .fcVer`); await p.waitForTimeout(200);
    comprobar(await p.evaluate(() => window.REX_ATRAS()) === 'si', 'atrás'); await p.waitForTimeout(200);
    comprobar(!(await p.$('dialog.verImagen')) && !!(await p.$(hoja)), 'atrás cierra solo el visor');
    const url = await p.$eval(`${hoja} .fcCabeza img[data-g="f"]`, e => e.src);
    await cerrar(p); await p.waitForTimeout(200);
    comprobar(url.startsWith('blob:') && await p.evaluate(u => fetch(u).then(() => false, () => true), url), 'blob liberado al cerrar');

    await abrir(p, 'j1');
    comprobar(await p.$(`${hoja} .fcCabeza.soloPortada`) && (await ancho(p, `${hoja} .fcPortada img`))[0] === 800, 'solo portada');
    const filtro = () => p.$eval(`${hoja} .fcFondo`, e => getComputedStyle(e).filter);
    comprobar((await ancho(p, `${hoja} .fcFondo`))[0] === 800 && await filtro() === 'none', 'fondo nítido con la grande');
    await jugarALaVista('solo portada'); await foto('solo_portada');
    // El ajuste «Fondo borroso en la ficha» se guarda y se puede quitar.
    const borroso = async () => {
      await cerrar(p); await p.waitForTimeout(150); await p.evaluate(() => window.RexMovilAjustes.abrir());
      await p.click('dialog[open] [data-k="borroso"]'); await foto('ajuste_borroso'); await p.click('dialog[open] [data-a="ok"]'); await abrir(p, 'j1');
      return [await filtro(), await p.evaluate(() => JSON.parse(localStorage.getItem('rex.movil.ajustes')).borroso)];
    };
    let r = await borroso(); comprobar(r[0].includes('blur') && r[1] === true, 'ajuste borroso ' + r);
    await jugarALaVista('borroso'); await foto('borroso');
    r = await borroso(); comprobar(r[0] === 'none' && r[1] === false, 'ajuste nítido ' + r);
    await abrir(p, 'j2');
    comprobar(await p.$(`${hoja} .fcCabeza.sinImagen`) && !(await p.$(`${hoja} .fcVer`)), 'sin imagen no se amplía');
    await foto('sin_imagen');

    // Un juego de antes: no hay copia grande; se saca una vez al abrir la ficha.
    await p.evaluate(u => { window.FALSO = { juego_titulo: Uint8Array.from(atob(u.split(',')[1]), c => c.charCodeAt(0)).buffer }; window.LLAMADAS = []; }, A.fondoG);
    await abrir(p, 'j3'); await abrir(p, 'j3');
    const pedidos = await p.evaluate(() => window.LLAMADAS.filter(x => x[0] === 'juego_titulo').length);
    comprobar(pedidos === 1 && (await ancho(p, `${hoja} .fcCabeza img[data-g="f"]`))[0] === 1600, 'juego de antes: se saca una vez ' + pedidos);

    // Quitar el fondo y borrar el juego se llevan su copia grande.
    const hay = () => p.evaluate(() => Object.keys(window.GRANDES).sort().join(' '));
    await abrir(p, 'j0'); await p.click(`${hoja} [data-a="sinfondo"]`); await p.waitForTimeout(300);
    comprobar(await hay() === 'j:j0:p j:j1:p j:j3:f', 'quitar fondo borra su grande: ' + await hay());
    await abrir(p, 'j1'); await p.click(`${hoja} [data-a="borrar"]`); await p.waitForTimeout(300);
    await p.click('dialog[open] [data-a="si"]'); await p.waitForTimeout(400);
    comprobar(await hay() === 'j:j0:p j:j3:f', 'borrar el juego borra su grande: ' + await hay());
    comprobar(!errores.length, errores.join(' | ')); await p.close();
  }
  // Consolas: fondo e icono del disco; el HTML se rehace y la grande no se vuelve a pedir.
  const { p, errores } = await abrirPagina(b, 360, 780, { ps: true });
  await p.evaluate(A => {
    window.GRANDES = { 'c:FIFA 13.iso:f': A.fondoG, 'c:FIFA 13.iso:p': A.portadaG };
    window.FALSO = { play_arte_lista: { 'FIFA 13.iso': { icono: A.portada, fondo: A.fondo } } };
    localStorage.setItem('rex.play.portada', '{}');
  }, A);
  await p.click('#btnPlay'); await p.waitForTimeout(600); await p.click('[data-tab="psp"]'); await p.waitForTimeout(300);
  await p.click('#psJuegos .psJuego:not(.psUltimo)[data-j="5"]'); await p.waitForTimeout(700);
  await p.click(`${hoja} [data-a="plegar"]`).catch(() => {}); await p.waitForTimeout(300);
  comprobar((await ancho(p, `${hoja} .fcCabeza img[data-g="f"]`))[0] === 1600, 'consola: grande tras rehacer la hoja');
  comprobar(await p.evaluate(() => window.LLAMADAS.filter(x => x[0] === 'grande_leer').length) === 2, 'consola: se lee una vez cada una');
  if (capturas) { await p.$eval(`${hoja} .tarjeta`, e => (e.scrollTop = 0)); await p.screenshot({ path: path.join(capturas, 'consola_360x780.png') }); }
  await p.click(`${hoja} .fcVer`); await p.waitForTimeout(200);
  comprobar(!!(await p.$(visor)), 'consola: visor');
  comprobar(!errores.length, errores.join(' | ')); await p.close();
}

/** La ficha del juego: cabecera, datos y sinopsis. */
async function fichas(b) {
  console.log('Ficha y sinopsis');
  const hoja = 'dialog[open]';
  const de = (p, c) => p.evaluate(c => window.LLAMADAS.filter(x => x[0] === c).map(x => x[1]), c);
  const caja = p => p.$eval(`${hoja} .fcSinopsis`, e => e.textContent);
  const abre = async (p, id = 'j1') => { await p.click(`#locales .local[data-id="${id}"] b`); await p.waitForTimeout(350); };
  const lista = () => juegos(3, 2).map(j => ({ ...j, agregado: 1760000000, ultima_vez: j.ultima_vez && 1766000000 }));
  const sinHorizontal = async p => comprobar(await p.$eval(`${hoja} .tarjeta`, e => e.scrollWidth <= e.clientWidth + 1), 'la ficha se sale a lo ancho');

  // La que trae el juego
  let { p, errores } = await abrirPagina(b, 360, 780, { lista: lista() });
  await p.evaluate(t => { window.FALSO = { sinopsis_leer: { texto: t, fuente: 'juego', enlace: '' } }; window.LLAMADAS = []; }, LARGA);
  await abre(p);
  const datos = await p.$$eval(`${hoja} .fcDatos div:not([hidden]) dt`, l => l.map(e => e.textContent));
  comprobar(datos.join() === 'Motor,Peso,Partidas,Última vez,Agregado', 'datos: ' + datos);
  comprobar((await caja(p)).includes('cartógrafa') && (await caja(p)).includes('Del propio juego'), 'sinopsis del juego');
  comprobar(await p.isVisible(`${hoja} .fcMas`), '«Leer más» si no cabe');
  await p.click(`${hoja} .fcMas`); await p.waitForTimeout(100);
  comprobar((await p.$eval(`${hoja} .fcMas`, e => e.textContent)) === 'Leer menos', '«Leer menos»');
  comprobar(await p.evaluate(() => document.querySelector('dialog[open] [data-a="jugar"]').compareDocumentPosition(document.querySelector('dialog[open] .fcSinopsis')) & 4), '▶ antes de la sinopsis');
  await sinHorizontal(p);
  comprobar(!(await de(p, 'sinopsis_buscar')).length, 'con sinopsis no busca');
  await p.click(`${hoja} [data-a="modo-maximo"]`); await p.waitForTimeout(350);
  comprobar((await p.$$(hoja)).length === 1 && (await de(p, 'sinopsis_leer')).length === 1, 'cambiar la velocidad no la pide otra vez');
  if (capturas) { fs.mkdirSync(capturas, { recursive: true }); await p.$eval(`${hoja} .tarjeta`, e => (e.scrollTop = 0)); await p.screenshot({ path: path.join(capturas, 'ficha_rpg.png') }); await p.setViewportSize({ width: 800, height: 360 }); await p.waitForTimeout(400); await p.screenshot({ path: path.join(capturas, 'ficha_rpg_acostado.png') }); await sinHorizontal(p); }
  comprobar(!errores.length, errores.join(' | ')); await p.close();

  // Permiso la primera vez, no encontrada, texto de fuera y escribirla
  ({ p, errores } = await abrirPagina(b, 360, 780, { lista: lista() }));
  await p.evaluate(() => { window.LLAMADAS = []; });
  await abre(p);
  comprobar((await caja(p)).includes('manda solo el nombre') && !(await de(p, 'sinopsis_buscar')).length, 'no busca sin permiso');
  await p.click(`${hoja} [data-s="buscar"]`); await p.waitForTimeout(200);
  comprobar((await caja(p)).includes('No encontré la sinopsis'), 'no encontrada');
  comprobar(await p.evaluate(() => localStorage.getItem('rex.sinopsis')) === '1', 'permiso anotado');
  if (capturas) { await p.screenshot({ path: path.join(capturas, 'ficha_sin_sinopsis.png') }); await p.setViewportSize({ width: 800, height: 360 }); await p.waitForTimeout(400); await p.screenshot({ path: path.join(capturas, 'ficha_sin_sinopsis_acostado.png') }); await p.setViewportSize({ width: 360, height: 780 }); }
  await cerrar(p); await abre(p);
  comprobar((await de(p, 'sinopsis_buscar')).length === 1, 'no repite la búsqueda al reabrir');
  await cerrar(p); await abre(p, 'j0');
  comprobar((await de(p, 'sinopsis_buscar')).length === 2, 'en otra ficha busca sola');
  await p.evaluate(() => { window.ENCONTRADA = { texto: 'Hola <img src=x onerror="window.PWN=1">', fuente: 'Wikipedia', enlace: 'https://es.wikipedia.org/wiki/X' }; });
  await p.click(`${hoja} [data-s="buscar"]`); await p.waitForTimeout(300);
  comprobar((await caja(p)).includes('<img src=x') && !(await p.$(`${hoja} .fcSinopsis img`)) && !(await p.evaluate(() => window.PWN)), 'texto de fuera escapado');
  comprobar(!(await p.isVisible(`${hoja} .fcMas`)), 'texto corto sin «Leer más»');
  await p.click(`${hoja} [data-s="enlace"]`); await p.waitForTimeout(100);
  comprobar((await de(p, 'plugin:opener|open_url'))[0]?.url === 'https://es.wikipedia.org/wiki/X', 'abre la fuente');
  await p.click(`${hoja} [data-s="escribir"]`); await p.fill(`${hoja} textarea`, 'Mi resumen'); await p.click(`${hoja} [data-s="guardar"]`); await p.waitForTimeout(200);
  comprobar((await caja(p)).includes('Mi resumen') && (await caja(p)).includes('Escrita por ti'), 'escribirla');
  comprobar((await de(p, 'sinopsis_guardar'))[0]?.clave === 'j:j0', 'clave RPG');
  comprobar(!errores.length, errores.join(' | ')); await p.close();

  // Ficha cerrada mientras busca
  ({ p, errores } = await abrirPagina(b, 360, 780, { lista: lista() }));
  await p.evaluate(() => { localStorage.setItem('rex.sinopsis', '1'); window.TARDA = 700; window.ENCONTRADA = { texto: 'Tarde', fuente: 'Steam', enlace: '' }; window.LLAMADAS = []; });
  await abre(p); await cerrar(p); await p.waitForTimeout(900);
  comprobar(!(await p.$('dialog')) && !errores.length, 'cerrada mientras busca ' + errores.join(' | '));
  await abre(p);
  comprobar((await caja(p)).includes('Tarde') && (await de(p, 'sinopsis_buscar')).length === 1, 'al reabrir usa lo buscado');
  await p.close();

  // En inglés: sin traductor lo dice; con el PC se traduce sola; con clave, al tocar; si falla queda igual.
  const INGLES = 'First line of the story. Second one here.\n\nLast part.';
  for (const como of ['nadie', 'pc', 'clave', 'pc-viejo', 'suya']) {
    ({ p, errores } = await abrirPagina(b, 360, 780, { lista: lista() }));
    await p.evaluate(([t, como]) => {
      window.LLAMADAS = []; window.PIDE = null;
      window.FALSO = { sinopsis_leer: { texto: t, fuente: como === 'suya' ? 'juego' : 'Steam', enlace: 'https://x.com/', idioma: 'en' } };
      if (como === 'suya') { localStorage.setItem('rex.sinopsis', '1'); window.ENCONTRADA = { texto: 'En español', fuente: 'Wikipedia', enlace: '', idioma: 'es' }; }
      if (como.startsWith('pc')) { REX.hayPC = () => true; REX.invoke = async (c, a) => { window.PIDE = a; if (como === 'pc-viejo') throw 'Idioma no disponible'; return a.textos.map(x => 'PC ' + x); }; }
      if (como === 'clave') REX.traductor = () => ({ tipo: 'deepl' });
    }, [INGLES, como]);
    await abre(p); await p.waitForTimeout(200);
    const T = `${hoja} [data-s="traducir"]`;
    if (como === 'nadie') { await p.click(T); await p.waitForTimeout(100); comprobar((await p.textContent('body')).includes('Para traducirla') && !(await de(p, 'sinopsis_trozos')).length, 'sin traductor lo dice'); }
    if (como === 'clave') { comprobar(!(await de(p, 'sinopsis_trozos')).length, 'con clave no gasta sola'); await p.click(T); await p.waitForTimeout(200); }
    const t = await p.$eval(`${hoja} .fcTexto`, e => e.textContent), q = await p.evaluate(() => window.PIDE);
    if (como === 'pc') comprobar(t === 'PC First line of the story. Second one here.\n\nPC Last part.' && q.origen === 'en' && q.destino === 'es', 'traducida por el PC: ' + t);
    if (como === 'clave') comprobar(t.startsWith('CLAVE First') && (await caja(p)).includes('Traducida') && (await caja(p)).includes('De Steam') && !(await p.$(T)), 'traducida con clave: ' + t);
    if (como === 'pc-viejo') comprobar(t === INGLES && !!(await p.$(T)), 'si el PC no puede, queda el original');
    if (como === 'suya') comprobar(t === 'En español' && (await de(p, 'sinopsis_buscar'))[0].soloSuyo === true, 'prefiere una en español a la del juego en inglés: ' + t);
    if (capturas && como === 'clave') await p.screenshot({ path: path.join(capturas, 'ficha_traducida.png') });
    comprobar(!errores.length, como + ': ' + errores.join(' | ')); await p.close();
  }

  // PS2
  ({ p, errores } = await abrirPagina(b, 360, 780, { ps: true }));
  await p.click('#btnPlay'); await p.waitForTimeout(600); await p.click('[data-tab="ps2"]');
  await p.evaluate(t => { window.FALSO = { sinopsis_leer: { texto: t, fuente: 'Wikipedia', enlace: 'https://es.wikipedia.org/wiki/X' }, guardadas_lista: [{}, {}], ps1_opciones: [{ id: 'x', nombre: 'X', ayuda: '', explica: '', ahorro: '1', equilibrado: '1', bonito: '1', gusto: '1', valores: [{ v: '1', t: '1' }] }], play_opciones: [{ id: 'x', nombre: 'X', ayuda: '', explica: '', ahorro: '1', equilibrado: '1', bonito: '1', valores: [{ v: '1', t: '1' }] }], play_estado: { juegos: 'Juegos', psp: '', ps2: 'ARMSX2' } }; window.LLAMADAS = []; }, LARGA);
  await p.click('#psJuegos [data-j="0"]'); await p.waitForTimeout(600);
  comprobar((await caja(p)).includes('De Wikipedia') && (await de(p, 'sinopsis_leer'))[0]?.clave === 'c:FIFA 14.iso', 'sinopsis de consola');
  comprobar((await p.$eval(`${hoja} [data-d="Partidas"] dd`, e => e.textContent)) === '2', 'partidas de PS2');
  await p.click(`${hoja} [data-a="plegar"]`); await p.waitForTimeout(200);
  comprobar((await caja(p)).includes('cartógrafa') && (await de(p, 'sinopsis_leer')).length === 1 && (await de(p, 'guardadas_lista')).length === 1, 'redibujar no la pide otra vez');
  await sinHorizontal(p);
  if (capturas) { await p.$eval(`${hoja} .tarjeta`, e => (e.scrollTop = 0)); await p.screenshot({ path: path.join(capturas, 'ficha_ps2.png') }); await p.setViewportSize({ width: 800, height: 360 }); await p.waitForTimeout(400); await p.screenshot({ path: path.join(capturas, 'ficha_ps2_acostado.png') }); await sinHorizontal(p); }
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
  await automatico(b);
  await fichas(b);
  await banners(b);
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
    await q.screenshot({ path: path.join(capturas, 'ficha_ps2_opciones.png') });
    await q.click('dialog[open] [data-a="borrar"]'); await q.waitForTimeout(500);
    await q.screenshot({ path: path.join(capturas, 'borrar_ps2.png') }); await q.close();
  }
  await b.close(); srv.close();
  console.log(fallos ? `${fallos} fallos` : 'Todo bien');
  process.exit(fallos ? 1 : 0);
})();
