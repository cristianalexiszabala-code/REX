// Uso: node mv.js <corescript> <carpeta con los menús preparados> <carpeta vacía> <capturas>
// Abre el motor libre de MV en Chromium y usa el menú como un jugador.
const fs = require('fs'), path = require('path'), assert = require('assert');
const { chromium } = require('playwright');
const { crearMV } = require('../juegos/muestras/rpgmv.js');
const [CORE, MENUS, DIR, FOTOS] = process.argv.slice(2).map(p => path.resolve(p));

(async () => {
  crearMV(DIR, { core: CORE, nw: false, letra: '/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf' });
  const www = path.join(DIR, 'www'), sis = path.join(www, 'data/System.json');
  const s = JSON.parse(fs.readFileSync(sis));
  s.variables = ['', 'Friendship', 'goldCost', '', 'Nombre']; s.switches = ['', 'Met the old man'];
  fs.writeFileSync(sis, JSON.stringify(s));
  fs.copyFileSync(path.join(MENUS, 'REX_Menu.js'), path.join(www, 'js/plugins/REX_Menu.js'));
  fs.writeFileSync(path.join(www, 'js/plugins.js'), 'var $plugins =\n[\n{"name":"REX_Menu","status":true,"description":"","parameters":{}}\n];\n');

  const b = await chromium.launch({ args: ['--allow-file-access-from-files', '--use-gl=swiftshader', '--enable-unsafe-swiftshader'] });
  const p = await b.newPage({ viewport: { width: 816, height: 700 }, deviceScaleFactor: 2 });
  const errores = []; p.on('pageerror', e => errores.push(e.message));
  p.on('console', m => { if (m.text().includes('[REX]')) errores.push(m.text()); });
  await p.goto('file://' + www + '/index.html');
  const espera = f => p.waitForFunction(f, null, { timeout: 60000 });
  const texto = () => p.locator('#rexm .cuerpo').innerText();
  const tecla = () => p.keyboard.press('Insert');
  const pestana = t => p.click(`#rexm [data-tab="${t}"]`);
  const escribe = async (k, v) => { const c = p.locator(`#rexm input[data-k="${k}"]`).first(); await c.fill(String(v)); await c.press('Enter'); };
  const lee = f => p.evaluate(f);

  await espera(() => window.SceneManager && SceneManager._scene instanceof Scene_Title && SceneManager._scene.isActive());
  await tecla();
  assert(/Empieza o carga/.test(await texto()), 'en el título no hay trucos');
  await tecla();

  await p.evaluate(() => { DataManager.setupNewGame(); $gameSelfSwitches.setValue([1, 1, 'A'], true); SceneManager.goto(Scene_Map); });
  await espera(() => SceneManager._scene instanceof Scene_Map && SceneManager._scene.isActive());
  await tecla(); await tecla(); // foto
  await p.evaluate(() => { $gameParty.gainGold(500); $gameVariables.setValue(3, 77); $gameVariables.setValue(4, 'Ana'); });
  await tecla();
  let t = await texto();
  assert(/Lo que acaba de cambiar/.test(t) && /0 → 500/.test(t) && /Variable #3/.test(t), t);
  assert(/Lo más común/.test(t) && /Friendship/.test(t) && !/goldCost/.test(t.split('Ayudas')[0].split('Lo más común')[1]), t);
  await p.screenshot({ path: path.join(FOTOS, 'mv_cambios.png') });

  await escribe('g', 1234);
  assert.equal(await lee(() => $gameParty.gold()), 1234);
  assert(/1 cambio sin guardar/.test(await p.locator('#rexm header').innerText()));
  await escribe('v1', 9);
  assert.equal(await lee(() => $gameVariables.value(1)), 9);
  await p.click('#rexm [data-a="deshacer"]');
  assert.equal(await lee(() => $gameVariables.value(1)), 0, 'deshacer');
  await p.screenshot({ path: path.join(FOTOS, 'mv_general.png') });

  await pestana('grupo');
  await escribe('a1.p2', 250);
  assert.equal(await lee(() => $gameActors.actor(1).param(2)), 250, 'ataque');
  await escribe('a1.lv', 10);
  assert.equal(await lee(() => $gameActors.actor(1).level), 10);
  await escribe('a1.hp', 999999);
  assert(await lee(() => $gameActors.actor(1).hp === $gameActors.actor(1).mhp), 'tope de vida');
  await p.click('#rexm [data-hab="1"]');
  await p.click('#rexm [data-alt="a1.k2"]');
  assert(await lee(() => $gameActors.actor(1).isLearnedSkill(2)));
  await p.screenshot({ path: path.join(FOTOS, 'mv_grupo.png') });

  await pestana('objetos');
  await escribe('Objeto1', 42);
  assert.equal(await lee(() => $gameParty.numItems($dataItems[1])), 42);
  await escribe('Objeto1', 500);
  assert.equal(await lee(() => $gameParty.numItems($dataItems[1])), 99, 'tope de objetos');

  await pestana('variables');
  assert.equal(await p.locator('#rexm input[data-k="v3"]').count(), 0, 'sin nombre: escondida');
  await p.fill('#rexFiltro', '77');
  assert.equal(await p.locator('#rexm input[data-k="v3"]').count(), 1, 'buscar por número');
  await p.fill('#rexFiltro', '');
  await escribe('v4', 'Lisa');
  assert.equal(await lee(() => $gameVariables.value(4)), 'Lisa');
  await escribe('v1', 'hola');
  assert.equal(await lee(() => $gameVariables.value(1)), 0, 'no cambia de tipo');
  await escribe('v1', 30);
  await p.click('#rexm [data-fijar="v1"]');
  await tecla();
  await p.evaluate(() => $gameVariables.setValue(1, 5));
  await p.waitForTimeout(300);
  assert.equal(await lee(() => $gameVariables.value(1)), 30, 'fijado');

  // Combate: el daño no baja la vida del grupo y los enemigos quedan con 1.
  await tecla(); await pestana('general');
  assert.equal(await p.locator('#rexm [data-a="uno"]').count(), 0, 'fuera de combate no sale');
  await p.click('#rexm [data-a="inmortal"]'); await tecla();
  // El juego de muestra no trae dibujos de combate: se empieza sin abrir su pantalla.
  await p.evaluate(() => { BattleManager.setup(1, true, false); $gameParty.onBattleStart(); });
  await tecla(); await p.click('#rexm [data-a="uno"]'); await tecla();
  assert.deepEqual(await lee(() => $gameTroop.members().map(e => e.hp)), [1]);
  const golpe = () => p.evaluate(() => { const a = $gameActors.actor(1), g = new Game_Action($gameTroop.members()[0]); a.setHp(a.mhp); g.setAttack(); g.executeHpDamage(a, 20); return a.mhp - a.hp; });
  assert.equal(await golpe(), 0, 'siempre llenas');
  await tecla(); await p.click('#rexm [data-a="inmortal"]'); await tecla();
  assert.equal(await golpe(), 20, 'apagado: el daño vuelve');
  await p.evaluate(() => { const g = new Game_Action($gameActors.actor(1)); g.setAttack(); g.executeHpDamage($gameTroop.members()[0], 5); });
  assert(await lee(() => $gameTroop.isAllDead()), 'un golpe basta');
  await p.evaluate(() => { $gameParty.onBattleEnd(); $gameTroop.clear(); $gameActors.actor(1).recoverAll(); });

  await tecla(); await pestana('general');
  await p.click('#rexm [data-a="guardar"]');
  await espera(() => SceneManager._scene instanceof Scene_Save && SceneManager._scene.isActive());
  assert.equal(await lee(() => REX_MENU.estado.abierto), false);
  assert.equal(await lee(() => DataManager.saveGame(1)), true);
  assert.equal(await lee(() => REX_MENU.estado.cambios), 0, 'contador a cero al guardar');
  await p.evaluate(() => { $gameParty.gainGold(1); DataManager.loadGame(1); SceneManager.goto(Scene_Map); });
  assert.deepEqual(await lee(() => [$gameParty.gold(), $gameVariables.value(1), $gameActors.actor(1).param(2), REX_MENU.estado.fijos.length]), [1234, 30, 295, 0]); // 250 puesto en nivel 1, más lo que sube a nivel 10
  assert.deepEqual(errores, []);
  console.log('MV: todo bien');
  await b.close();
})().catch(e => { console.error(e.message); process.exit(1); });
