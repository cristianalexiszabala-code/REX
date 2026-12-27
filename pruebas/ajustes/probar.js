// Ajustes por módulos y módulo Colores. Uso: node pruebas/ajustes/probar.js [carpeta-para-capturas]
const { chromium } = require('playwright');
const path = require('path'), assert = require('assert');
const URL_ = 'file://' + path.resolve(__dirname, '../../ui/index.html');
const DE_ANTES = 'ui.modo ui.acento ui.tema ui.transparencia ui.desenfoque ui.esquinas ui.texto ui.densidad ui.fuente ui.contraste fondo.id fondo.imagen fondo.escritorio fondo.soloEste fondo.velocidad fondo.cursor fondo.deriva fondo.ondaClic fondo.luzCursor fondo.brillo fondo.contraste fondo.saturacion fondo.tono fondo.vineta fondo.grano fondo.fundido fondo.porJuego fondo.oscurecer anim.activas anim.velocidad anim.fisica anim.transicion anim.entrada anim.inclinacion anim.reflejo anim.magnetico anim.onda anim.chispas anim.intro anim.arranque anim.introSalida anim.reducir bt.estilo bt.borde bt.destello bt.resplandor bt.forma bt.vista rend.calidad rend.fps rend.fpsSinFoco rend.modoJuego rend.quieto rend.autoBajar rend.verFps rend.aceleracion son.activos son.volumen son.hover voz.activa voz.motor voz.volumen voz.velocidad voz.avisos voz.pais jg.portadaPropia jg.forma jg.tamano jg.orden jg.verMotor jg.acelerador tr.idioma tr.avisar masc.activa masc.personaje masc.estilo masc.tamano masc.consejos masc.reacciones masc.apartarse masc.fisica at.paleta at.modMenu at.ajustes at.fondo at.perfil ini.preguntas ini.tutorial dt.exportar dt.importar dt.restablecer dt.estadisticas idioma.app idioma.hora idioma.temperatura ui.sombras ui.bordes ui.iconos ui.reloj ui.avatar ui.desplazamiento ui.barraDesplazamiento fondo.horario fondo.porPantalla fondo.desenfoqueMenus anim.hover anim.cursorEstela anim.confeti ini.abrirEn ini.saludo ini.seguir ini.recientes ini.paraTi ini.estadisticas ini.banner mon.intervalo mon.overlay mon.posicion mon.tamano mon.opacidad mon.verFps mon.verGen mon.verBajo mon.verMs mon.verCpu mon.verGpu mon.verTemp mon.verRam mon.verVram mon.verBat mon.fpsPermiso mon.alertaTemp not.windows not.sonido not.noMolestar not.duracion not.posicion not.actualizaciones ch.confirmar ch.opacidad ch.tamano ch.posicion ch.pausa ch.favoritos acc.daltonismo acc.cursor acc.foco acc.subtitulos acc.enlaces acc.tooltips acc.mando av.carpeta av.arranque av.cache av.inicioWindows av.inicioOculto av.preguntarCerrar av.bandeja ac.version ac.novedades ac.creditos ac.problema'.split(' '); // catálogo de v0.43 (77bd422)
const NUEVOS = ['ui.texto', 'ui.contraste', 'ui.densidad', 'ui.esquinas', 'ui.transparencia', 'ui.fuente', 'anim.reducir', 'anim.activas', 'acc.cursor', 'jg.tamano', 'jg.orden', 'ini.abrirEn',
  'not.duracion', 'not.posicion', 'not.sonido', 'tr.idioma', 'ch.confirmar', 'ui.acento', 'rend.calidad', 'rend.fps', 'son.activos', 'masc.activa', 'masc.personaje', 'masc.estilo', 'idioma.app',
  'dt.exportar', 'dt.importar', 'dt.restablecer', 'jg.verTiempo', 'jg.minimizar', 'ini.reloj', 'tr.proveedor', 'tr.lote', 'fondo.activo', 'fondo.anim', 'fondo.solo', 'rend.adaptable',
  'voz.descarga', 'ui.diseno', 'col.estilo', 'col.paleta', 'col.acento2', 'col.panel', 'col.texto', 'col.vista', 'perfil.cuenta',
  'nav.modo', 'nav.nieve', 'nav.colores', 'nav.luces', 'fie.modo', 'fie.pais'];
const capturas = process.argv[2];

async function nuevaPagina(nav, errores, pref) {
  const ctx = await nav.newContext({ viewport: { width: 1280, height: 800 } });
  await ctx.addInitScript(pref => {
    if (sessionStorage.getItem('puesto')) return; sessionStorage.setItem('puesto', '1');
    localStorage.setItem('rex-idioma-elegido', '1'); localStorage.setItem('rex.linux.avisoVisto', '1');
    localStorage.setItem('rex.tutorial', '{"pc":1,"cel":1,"que":1}'); sessionStorage.setItem('rex-saludo', '1');
    if (pref) localStorage.setItem('rex-pref', JSON.stringify(pref));
  }, pref);
  const p = await ctx.newPage();
  p.on('pageerror', e => errores.push(String(e)));
  p.on('console', m => m.type() === 'error' && !/ERR_FILE_NOT_FOUND|Failed to load resource/.test(m.text()) && errores.push(m.text()));
  await p.goto(URL_); await p.waitForTimeout(1200);
  return p;
}
async function abrir(nav, errores, pref) {
  const p = await nuevaPagina(nav, errores, pref);
  // El comienzo de 3 pasos: en cada paso se pulsa el botón del pie («Continuar», «Ahora no», «Empezar»).
  const apodo = p.locator('.rxp-capa input[placeholder*=apodo], .rxp-capa #rx3p-nom');
  if (await apodo.count()) await apodo.first().fill('Prueba');
  for (let i = 0; i < 6 && await p.locator('.rxp-capa .rxp-btn').count(); i++) {
    // Con clics del DOM: las tarjetas se mueven al entrar y Playwright las ve «inestables».
    await p.evaluate(() => { const c = document.querySelector('.rxp-capa'); c?.querySelector('[data-meta][aria-pressed="false"]') && !c.querySelector('[data-meta][aria-pressed="true"]') && c.querySelector('[data-meta]').click(); });
    await p.evaluate(() => { const c = document.querySelector('.rxp-capa'); (c?.querySelector('.rx3p-pie .rxp-btn') || c?.querySelector('.rxp-btn'))?.click(); });
    await p.waitForTimeout(500);
  }
  for (let i = 0; i < 3; i++) { await p.waitForTimeout(400); await p.keyboard.press('Escape'); }
  await p.evaluate(() => { window.RexRecorrido?.cerrar?.(); window.ir('ajustes'); });
  await p.waitForSelector('#ajPanel .rxa-mod');
  return p;
}
const foto = async (p, n) => { if (capturas) { await p.waitForTimeout(500); await p.screenshot({ path: path.join(capturas, n + '.png') }); } };
const modulo = async (p, id) => { await p.evaluate(() => { const b = document.querySelector('.rxa-volver'); if (b && !b.hidden) b.click(); }); await p.click(`.rxa-mod[data-mod="${id}"]`); };
const colores = p => p.evaluate(() => ['.boton', '.nav-item.activo', '.tarjeta'].map(s => { const e = s === '.boton' ? document.querySelector('.rxa-prev .boton') : s === '.tarjeta' ? document.querySelector('#ajEstilo') : document.querySelector(s);
  const c = getComputedStyle(e); return [c.backgroundColor, c.color].join(' '); }).concat(getComputedStyle(document.querySelector('.nav-indicador')).backgroundColor));
const valor = (p, k) => p.evaluate(k => window.RexAjustes.v[k], k);

(async () => {
  const nav = await chromium.launch(), errores = [];
  const p = await abrir(nav, errores);
  await foto(p, '1-rejilla');

  // 1 y 2: todo visible en su módulo, sin repetidos
  const vistas = [];
  for (const id of await p.$$eval('.rxa-mod', l => l.map(b => b.dataset.mod))) {
    await modulo(p, id);
    const r = await p.$$eval(`.rxa-sec[data-sec="${id}"] [data-fila]`, l => l.map(e => [e.dataset.fila, !!e.offsetParent]));
    assert(r.length, 'módulo vacío: ' + id);
    for (const [k, ve] of r) { assert(ve, `escondido: ${k} (${id})`); vistas.push(k); }
    const ancho = await p.evaluate(() => { const c = document.querySelector('.contenido'); return c.scrollWidth - c.clientWidth; });
    assert(ancho <= 1, `se desborda ${id}: ${ancho}px`);
  }
  for (const k of [...DE_ANTES, ...NUEVOS]) assert(vistas.includes(k), 'falta ' + k);
  assert.strictEqual(new Set(vistas).size, vistas.length, 'repetidos: ' + vistas.filter((k, i) => vistas.indexOf(k) !== i));
  assert(await p.locator('#ajCofre').count() === 1 && await p.locator('#ajLimpieza').count() === 1);

  assert(await p.evaluate(() => document.documentElement.scrollHeight <= innerHeight + 1), 'la ventana entera se puede desplazar');

  // 3: paletas
  await modulo(p, 'colores');
  const antes = await colores(p); await foto(p, '2-colores');
  await p.click('.rxa-pal [data-v="fuego"]'); await p.waitForTimeout(500);
  const fuego = await colores(p); await foto(p, '3-colores-fuego');
  antes.forEach((c, i) => i !== 1 && assert.notStrictEqual(c, fuego[i], 'no cambió #' + i + ' ' + c));
  await p.click('.rxa-col[data-k="col.acento2"] [data-v="#3ddcc4"]');
  assert.strictEqual(await valor(p, 'col.paleta'), 'mano');
  await p.click('.rxa-pal [data-v="auto"]'); await p.waitForTimeout(500);
  assert.deepStrictEqual(await colores(p), antes, 'Automático no deja igual que antes');
  const malos = await p.evaluate(async () => {
    const A = window.RexAjustes, C = window.RexColores, out = [], v = Object.assign({}, A.v), tema = document.body.dataset.theme;
    const hex = c => { const x = document.createElement('canvas').getContext('2d'); x.fillStyle = c; return x.fillStyle; };
    for (const t of ['neon', 'pop', 'suave']) for (const pal of C.paletas) {
      document.body.dataset.theme = t;
      C.aplicar(Object.assign({}, v, { 'col.paleta': pal[0], 'ui.acento': pal[2], 'col.acento2': pal[3], 'col.panel': pal[4] }));
      const s = getComputedStyle(document.body), g = k => hex(s.getPropertyValue(k).trim());
      for (const [a, b] of [['--text', '--panel-solid'], ['--muted', '--panel-solid'], ['--on-accent', '--accent']]) { const r = C.contraste(g(a), g(b)); if (!(r >= 4.5)) out.push(`${t} ${pal[0]} ${a}: ${r.toFixed(2)}`); }
    }
    document.body.dataset.theme = tema; C.aplicar(v); return out;
  });
  assert.deepStrictEqual(malos, [], 'poco contraste');

  // 5: buscador, volver, teclado, Cofre, Limpieza, modo, exportar/importar
  await p.keyboard.press('Escape'); assert(await p.locator('.rxa-mods').isVisible(), 'Esc no vuelve a la rejilla');
  await p.fill('.rxa-bus input', 'temperatura');
  assert(await p.locator('[data-fila="mon.verTemp"]').isVisible() && await p.locator('[data-fila="idioma.temperatura"]').isVisible());
  await p.click('.rxa-volver'); assert(await p.locator('.rxa-mods').isVisible());
  await p.evaluate(() => window.ir('inicio')); assert.strictEqual(await p.locator('.rxa').count(), 0);
  assert.strictEqual(await p.locator('#pag-ajustes > #ajEstilo').count(), 1, 'la tarjeta no volvió a su sitio');
  await p.keyboard.press('Control+,'); await p.waitForSelector('.rxa-mods');
  await p.evaluate(() => { window.ir('inicio'); window.RexCofre.abrir(); }); await p.waitForSelector('#ajCofre', { state: 'visible' });
  await p.evaluate(() => window.RexLimpieza.abrir()); await p.waitForSelector('#ajLimpieza', { state: 'visible' });
  // con Ajustes cerrado, cambiar de modo no devuelve el fondo elegido en otra parte
  await p.evaluate(async () => { window.ir('inicio'); window.escena('galaxia'); await window.RexModo('bonito'); });
  assert.strictEqual(await valor(p, 'fondo.id'), 'galaxia');
  await p.evaluate(() => window.ir('ajustes')); await p.waitForSelector('.rxa-mods');
  await p.evaluate(() => window.RexModo('liviano')); await p.waitForTimeout(400);
  assert.strictEqual(await valor(p, 'rend.fps'), 30);
  assert.strictEqual(await p.evaluate(() => PREF.fondoFps), 30);
  await modulo(p, 'datos');
  await p.click('[data-rst="datos"]', { timeout: 500 }).catch(() => {});
  const [baja] = await Promise.all([p.waitForEvent('download'), p.click('[data-accion="exportar"]')]);
  const archivo = await baja.path();
  await modulo(p, 'juegos'); await p.click('[data-fila="jg.verTiempo"] .rxa-sw');
  assert.strictEqual(await p.evaluate(() => document.body.classList.contains('sin-tiempo')), true);
  await modulo(p, 'datos');
  const [sel] = await Promise.all([p.waitForEvent('filechooser'), p.click('[data-accion="importar"]')]);
  await sel.setFiles(archivo); await p.waitForTimeout(500);
  assert.strictEqual(await valor(p, 'jg.verTiempo'), true, 'importar no repuso');
  await modulo(p, 'apariencia'); await foto(p, '4-modulo-largo');
  if (capturas) for (const [w, h, t] of [[900, 700, 'suave'], [1920, 1080, 'pop']]) {
    await p.setViewportSize({ width: w, height: h }); await p.evaluate(t => window.tema(t), t); await p.click('.rxa-volver'); await foto(p, `extra-${t}-${w}`);
    await modulo(p, 'colores'); await foto(p, `extra-${t}-${w}-colores`); await modulo(p, 'apariencia');
  }

  // 4: migración una sola vez
  const q = await abrir(nav, errores, { texto: 115, movimiento: 'nada', avisosPos: 'abajo-izq', paginaInicio: 'inicio', minimizarJugar: true, portadas: 'grande', tema: 'neon', escena: 'estilo', anim: true, fondo: true });
  assert.deepStrictEqual(await q.evaluate(() => ['ui.texto', 'anim.reducir', 'not.posicion', 'jg.minimizar', 'jg.tamano'].map(k => window.RexAjustes.v[k])), [115, 'si', 'ii', true, 130]);
  await q.evaluate(() => window.RexAjustar({ 'ui.texto': 100 })); await q.waitForTimeout(600);
  await q.reload(); await q.waitForTimeout(2500);
  const despues = await q.evaluate(async () => (await window.RexAjustes.cargar(window.REX_APP?.perfil?.id))['ui.texto']);
  assert.strictEqual(despues, 100, 'la migración pisó un cambio nuevo');

  // 6: lo que se cambia antes de entrar al perfil no se pierde, y dos cambios a la vez no se pisan
  const n = await nuevaPagina(nav, errores);
  assert(await n.evaluate(() => !window.REX_APP), 'el perfil entró antes de tiempo');
  await n.evaluate(() => window.ir('ajustes')); await n.waitForSelector('#ajPanel .rxa-mod');
  await n.evaluate(() => window.RexAjustar({ 'ui.texto': 120 }));
  await n.locator('.rxp-capa input').first().fill('Prueba');
  for (let i = 0; i < 40 && !await n.evaluate(() => !!window.REX_APP); i++) {
    await n.evaluate(() => { const c = document.querySelector('.rxp-capa'); if (!c) return; if (!c.querySelector('[data-meta][aria-pressed="true"]')) c.querySelector('[data-meta]')?.click(); (c.querySelector('.rx3p-pie .rxp-btn') || c.querySelector('.rxp-btn'))?.click(); });
    await n.waitForTimeout(400);
  }
  assert(await n.evaluate(() => !!window.REX_APP?.perfil?.id), 'no entró al perfil');
  await n.waitForTimeout(1500);
  const guardado = k => n.evaluate(async k => (await window.RexAjustes.cargar(window.REX_APP.perfil.id))[k], k);
  assert.strictEqual(await guardado('ui.texto'), 120, 'se perdió lo cambiado antes de entrar al perfil');
  await n.evaluate(() => window.ir('inicio')); await n.waitForTimeout(600);
  await n.evaluate(() => Promise.all([window.RexAjustar({ 'ui.texto': 110 }), window.RexAjustar({ 'ui.densidad': 'compacta' })]));
  assert.deepStrictEqual([await guardado('ui.texto'), await guardado('ui.densidad')], [110, 'compacta'], 'un cambio pisó al otro');

  assert.deepStrictEqual(errores, [], 'errores en la consola');
  console.log('OK', vistas.length, 'ajustes visibles');
  await nav.close();
})().catch(e => { console.error(e.message); process.exit(1); });
