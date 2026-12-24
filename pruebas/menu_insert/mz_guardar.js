// MZ no tiene motor libre: se simula solo su saveGame, que responde con una promesa.
// Uso: node mz_guardar.js <REX_Menu.js>
const fs = require('fs'), vm = require('vm'), assert = require('assert');
const promesa = Promise.resolve(0), nada = () => {};
const DataManager = { saveGame: () => promesa };
const mundo = { window: {}, document: { addEventListener: nada }, localStorage: { getItem: () => null }, location: { pathname: '' }, setTimeout: nada, console, DataManager };
vm.runInNewContext(fs.readFileSync(process.argv[2], 'utf8'), mundo);
mundo.window.REX_MENU.estado.cambios = 2;
assert.strictEqual(DataManager.saveGame(1), promesa, 'devuelve lo mismo que el juego');
promesa.then(() => { assert.strictEqual(mundo.window.REX_MENU.estado.cambios, 0); console.log('MZ (simulado): todo bien'); });
