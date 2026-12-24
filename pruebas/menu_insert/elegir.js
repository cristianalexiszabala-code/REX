// Uso: node elegir.js <corescript> <copia de TyranoScript> <carpeta con los menús preparados> <carpeta vacía> <capturas>
// Al abrir el menú se elige entre «En vivo» y «Partida guardada». Se simula el Node de NW.js.
const fs = require('fs'), os = require('os'), path = require('path'), assert = require('assert');
const { chromium } = require('playwright');
const { crearMV } = require('../juegos/muestras/rpgmv.js');
const [CORE, TYRANO, MENUS, DIR, FOTOS] = process.argv.slice(2).map(p => path.resolve(p));
const TMP = path.join(DIR, 'tmp'), ABRIR = path.join(TMP, 'rex_menu_abrir.json'), VIVO = path.join(TMP, 'rex_menu_vivo.json');
const UI = path.join(__dirname, '../../ui');

/** Un `require` como el de NW.js, atendido desde aquí. */
async function conNode(p, principal) {
  const m = { existsSync: f => fs.existsSync(f), readFileSync: f => fs.readFileSync(f, 'utf8'), writeFileSync: (f, t) => fs.writeFileSync(f, t), unlinkSync: f => fs.unlinkSync(f) };
  // Con una petición síncrona: el menú usa las funciones síncronas de Node.
  await p.route('http://nodo.prueba/**', r => {
    const [f, ...a] = JSON.parse(r.request().postData());
    let v = null; try { v = m[f](...a) ?? null; } catch (e) { v = null; }
    r.fulfill({ headers: { 'access-control-allow-origin': '*' }, body: JSON.stringify(v) });
  });
  await p.addInitScript(({ principal, TMP }) => {
    const pide = f => (...a) => { const x = new XMLHttpRequest(); x.open('POST', 'http://nodo.prueba/', false); x.send(JSON.stringify([f, ...a])); return JSON.parse(x.responseText); };
    const junta = (...a) => a.join('/').replace(/\/+/g, '/');
    window.__req = n => ({ fs: { existsSync: pide('existsSync'), readFileSync: pide('readFileSync'), writeFileSync: pide('writeFileSync'), unlinkSync: pide('unlinkSync') }, path: { join: junta, dirname: d => d.replace(/\/[^/]*$/, '') }, os: { tmpdir: () => TMP } })[n];
    window.__proc = { mainModule: { filename: principal }, cwd: () => '/' };
  }, { principal, TMP });
}
// Solo el menú ve ese Node: el motor cree que está en un navegador.
const envolver = t => `(function(require,process){${t}\n})(window.__req,window.__proc);`;

async function probar(b, nombre, pagina, archivo, menu, panel, listo) {
  fs.rmSync(TMP, { recursive: true, force: true }); fs.mkdirSync(TMP, { recursive: true });
  fs.mkdirSync(path.dirname(archivo), { recursive: true });
  fs.writeFileSync(archivo, envolver(fs.readFileSync(path.join(MENUS, menu), 'utf8')));
  const p = await b.newPage({ viewport: { width: 816, height: 624 }, deviceScaleFactor: 2 }), errores = [];
  p.on('pageerror', e => errores.push(e.message)); p.on('console', m => { if (m.text().includes('[REX]')) errores.push(m.text()); });
  await conNode(p, pagina); await p.goto('file://' + pagina);
  await p.waitForFunction(listo, null, { timeout: 40000 }); await p.waitForTimeout(1000);
  assert.equal(JSON.parse(fs.readFileSync(VIVO)).dir, path.dirname(archivo), 'avisa que funciona');
  const c = p.locator(panel), pregunta = /Con cuál menú quieres trabajar/;
  await p.keyboard.press('Insert');
  assert(pregunta.test(await c.innerText()), 'pregunta al abrir');
  await p.screenshot({ path: path.join(FOTOS, `elegir_${nombre}.png`) });
  await p.keyboard.press('1');
  assert(!pregunta.test(await c.innerText()), 'el 1 entra en vivo');
  await p.getByText('Cambiar de menú').click();
  assert(pregunta.test(await c.innerText()), 'se puede volver a elegir');
  // REX abierto: borra el archivo y el menú de dentro se cierra.
  await p.keyboard.press('2'); await p.waitForTimeout(100);
  assert.equal(JSON.parse(fs.readFileSync(ABRIR)).dir, path.dirname(archivo));
  fs.unlinkSync(ABRIR); await p.waitForTimeout(500);
  assert.equal(await c.count(), 0, 'se cierra cuando REX lo atiende');
  // REX cerrado: lo dice y no deja el archivo.
  await p.keyboard.press('Insert'); await c.getByText('2 · 💾 Partida guardada').click(); await p.waitForTimeout(3500);
  assert(/REX no está abierto/.test(await p.locator('body').innerText()) && !fs.existsSync(ABRIR), 'REX cerrado');
  assert.deepEqual(errores, []);
  await p.close(); console.log(nombre + ': todo bien');
}

/** La ventana de trucos de REX, con las órdenes simuladas. */
async function ventana(b) {
  const p = await b.newPage({ viewport: { width: 440, height: 640 }, deviceScaleFactor: 2 }), errores = [];
  p.on('pageerror', e => errores.push(e.message));
  await p.addInitScript(() => {
    window.pedido = { carpeta: '/j/uno', nombre: 'Mi juego', pid: 77, elegir: true }; window.partidas = [];
    const oye = {}; window.lanzar = (n, d) => oye[n](({ payload: d }));
    const R = { trucos_pedido: () => { const p = window.pedido; window.pedido = null; return p; }, mem_procesos: () => [], mem_estado: () => ({ conectado: false }), cheats_listar: () => ({ guardados: window.partidas }),
      cheats_ficha: () => ({ secciones: [{ titulo: '💰 Dinero', explica: '', campos: [{ clave: 'oro', nombre: 'Oro', valor: 5, min: 0, max: 999, entero: true }] }] }) };
    window.__TAURI__ = { core: { invoke: async c => R[c]?.() }, event: { listen: async (n, f) => { oye[n] = f; } } };
  });
  await p.goto('file://' + path.join(UI, 'trucos.html')); await p.waitForTimeout(400);
  const ve = s => p.locator(s).isVisible();
  assert(await ve('#secElegir') && !await ve('#modoVivo') && !await ve('.modos'), 'pregunta primero');
  assert(/aún no ve partidas/.test(await p.innerText('#eAviso')), 'dice si uno no sirve');
  await p.keyboard.press('1');
  assert(await ve('#modoVivo') && !await ve('#modoPartida') && await p.inputValue('#procesos') === '77', 'en vivo, con el juego elegido');
  await p.evaluate(() => { partidas = [{ archivo: 'file1', titulo: 'Partida 1', fecha: 1, copias: 0 }]; lanzar('trucos-pedido', true); }); await p.waitForTimeout(200);
  assert(await ve('#secElegir'), 'la tecla vuelve a preguntar');
  await p.screenshot({ path: path.join(FOTOS, 'elegir_ventana.png') });
  await p.click('#ePartida'); await p.waitForTimeout(400);
  assert(await ve('#modoPartida') && await ve('#pLista'), 'abre la partida');
  await p.locator('#pLista input').fill('99'); await p.locator('#pLista input').press('Tab');
  await p.evaluate(() => lanzar('trucos-pedido', true)); await p.waitForTimeout(200);
  assert(await ve('#modoPartida'), 'con cambios a medias no pregunta');
  await p.evaluate(() => { window.pedido = { carpeta: '/j/dos', nombre: 'Otro', pid: null, elegir: false }; lanzar('trucos-pedido', false); }); await p.waitForTimeout(500);
  assert(await ve('#modoPartida') && !await ve('#secElegir') && /Guardar cambios$/.test(await p.innerText('#pGuardar')), 'elegido en el juego: directo, sin los cambios del otro');
  assert.deepEqual(errores, []); console.log('ventana: todo bien');
}

(async () => {
  const b = await chromium.launch({ args: ['--allow-file-access-from-files', '--use-gl=swiftshader', '--enable-unsafe-swiftshader', '--disable-web-security'] });
  await ventana(b);
  const mv = path.join(DIR, 'mv'), www = path.join(mv, 'www');
  crearMV(mv, { core: CORE, nw: false, letra: '/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf' });
  fs.writeFileSync(path.join(www, 'js/plugins.js'), 'var $plugins =\n[\n{"name":"REX_Menu","status":true,"description":"","parameters":{}}\n];\n');
  await probar(b, 'mv', path.join(www, 'index.html'), path.join(www, 'js/plugins/REX_Menu.js'), 'REX_Menu.js', '#rexm', () => window.SceneManager && SceneManager._scene instanceof Scene_Title && SceneManager._scene.isActive());
  const ty = path.join(DIR, 'ty'); fs.cpSync(TYRANO, ty, { recursive: true, filter: f => !/[\\/]\.git$/.test(f) });
  const h = path.join(ty, 'index.html'); fs.writeFileSync(h, fs.readFileSync(h, 'utf8').replace('</body>', '<script src="./data/others/REX_Menu_tyrano.js"></script></body>'));
  await probar(b, 'tyrano', h, path.join(ty, 'data/others/REX_Menu_tyrano.js'), 'REX_Menu_tyrano.js', '#rexMenuTyrano', () => window.TYRANO && TYRANO.kag && TYRANO.kag.stat.current_scenario.indexOf('title') >= 0);
  await b.close();
})().catch(e => { console.error(e.message); process.exit(1); });
