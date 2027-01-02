// Uso: node tyrano.js <copia de TyranoScript> <carpeta con los menús preparados> <carpeta vacía> <capturas>
// (git clone https://github.com/ShikemokuMK/tyranoscript)
const fs = require('fs'), path = require('path'), assert = require('assert');
const { chromium } = require('playwright');
const [MOTOR, MENUS, DIR, FOTOS] = process.argv.slice(2).map(p => path.resolve(p));

(async () => {
  fs.cpSync(MOTOR, DIR, { recursive: true });
  fs.mkdirSync(path.join(DIR, 'data/others'), { recursive: true });
  fs.copyFileSync(path.join(MENUS, 'REX_Menu_tyrano.js'), path.join(DIR, 'data/others/REX_Menu_tyrano.js'));
  const html = path.join(DIR, 'index.html');
  fs.writeFileSync(html, fs.readFileSync(html, 'utf8').replace('</body>', '<script src="./data/others/REX_Menu_tyrano.js"></script>\n</body>'));
  const b = await chromium.launch({ args: ['--allow-file-access-from-files'] });
  const p = await b.newPage({ viewport: { width: 960, height: 720 }, deviceScaleFactor: 2 });
  const errores = []; p.on('pageerror', e => errores.push(e.message));
  await p.goto('file://' + DIR + '/index.html');
  const lee = f => p.evaluate(f);
  const texto = () => p.locator('#rexMenuTyrano').innerText();
  // Al abrir pregunta con cuál menú trabajar: 1 es «En vivo».
  const tecla = async () => { await p.keyboard.press('Insert'); if (/Qué quieres hacer/.test(await p.locator('body').innerText())) await p.keyboard.press('1'); };
  const escena = n => p.waitForFunction(n => window.TYRANO && TYRANO.kag && TYRANO.kag.stat.current_scenario.indexOf(n) >= 0, n, { timeout: 30000 });

  await escena('title');
  await p.waitForTimeout(1500);
  await tecla();
  assert(/Empieza o carga/.test(await texto()), 'en el título no hay trucos');
  await tecla();
  await lee(() => TYRANO.kag.ftag.startTag('jump', { storage: 'scene1.ks' }));
  await escena('scene1'); await p.waitForTimeout(1500);
  await lee(() => { Object.assign(TYRANO.kag.stat.f, { money: '50', ana: { affection: 3 }, visto: false, goldCost: 9 }); });
  await tecla(); await tecla(); // foto
  await lee(() => { TYRANO.kag.stat.f.ana.affection = 4; });
  await tecla();
  let t = await texto();
  assert(/3 → 4/.test(t) && /Lo más usado/.test(t), t);

  const de = n => p.locator('#rexMenuTyrano div', { has: p.locator(`span[title="${n}"]`) }).last();
  await de('money').getByRole('button', { name: '+10', exact: true }).click();
  assert.strictEqual(await lee(() => TYRANO.kag.stat.f.money), '60', 'el texto sigue siendo texto');
  await de('ana › affection').locator('input').fill('80');
  await de('ana › affection').locator('input').press('Tab');
  await p.waitForTimeout(400);
  assert.strictEqual(await lee(() => TYRANO.kag.stat.f.ana.affection), 80);
  await p.getByRole('button', { name: 'Deshacer' }).click();
  assert.strictEqual(await lee(() => TYRANO.kag.stat.f.ana.affection), 4);
  await de('money').locator('button[title^="Fijar"]').click();
  await lee(() => { TYRANO.kag.stat.f.money = '1'; });
  await p.waitForTimeout(700);
  assert.strictEqual(await lee(() => TYRANO.kag.stat.f.money), '60', 'fijado');
  // La rueda sobre el menú no llega al juego.
  await lee(() => { window.ruedas = 0; document.addEventListener('wheel', () => window.ruedas++); document.addEventListener('mousewheel', () => window.ruedas++); });
  await p.mouse.move(480, 300); await p.mouse.wheel(0, 100); await p.waitForTimeout(300);
  assert.strictEqual(await lee(() => window.ruedas), 0);
  await p.screenshot({ path: path.join(FOTOS, 'tyrano.png') });

  // Guardar y cargar con el propio juego.
  await p.getByRole('button', { name: 'Guardar partida' }).click();
  await p.waitForSelector('.save_display_area', { timeout: 15000 }); await p.waitForTimeout(500);
  await p.locator('.save_display_area').first().click();
  await p.waitForFunction(() => { const d = TYRANO.kag.menu.getSaveData().data[0]; return d.stat && d.stat.f && d.stat.f.money === '60'; }, null, { timeout: 15000 });
  await lee(() => { TYRANO.kag.stat.f.money = '0'; TYRANO.kag.menu.loadGame(0); });
  await p.waitForFunction(() => TYRANO.kag.stat.f.money === '60', null, { timeout: 15000 });
  assert.deepStrictEqual(errores, []);
  console.log('Tyrano: todo bien');
  await b.close();
})().catch(e => { console.error(e.message); process.exit(1); });
