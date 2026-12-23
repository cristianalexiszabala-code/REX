// Juego de muestra «El bosque» para RPG Maker MV y MZ, hecho por REX (textos y dibujos propios).
// MV se puede ABRIR de verdad: usa el motor libre de MV (rpgtkoolmv/corescript, MIT).
// MZ no tiene motor libre: solo se arma con sus datos y partidas (no se abre).
// Firmado: CAZU
const fs = require('fs'), path = require('path'), zlib = require('zlib');

/** PNG sencillo (el juego solo necesita que las imágenes existan). */
function png(ancho, alto, color) {
  const crc = b => { let c = ~0; for (const x of b) { c ^= x; for (let k = 0; k < 8; k++) c = c & 1 ? c >>> 1 ^ 0xEDB88320 : c >>> 1; } return ~c >>> 0; };
  const trozo = (t, d) => { const n = Buffer.alloc(4); n.writeUInt32BE(d.length); const td = Buffer.concat([Buffer.from(t), d]); const c = Buffer.alloc(4); c.writeUInt32BE(crc(td)); return Buffer.concat([n, td, c]); };
  const ihdr = Buffer.alloc(13); ihdr.writeUInt32BE(ancho, 0); ihdr.writeUInt32BE(alto, 4); ihdr.set([8, 6, 0, 0, 0], 8);
  const filas = Array.from({ length: alto }, (_, y) => Buffer.from([0, ...Array.from({ length: ancho }, (_, x) => color(x, y)).flat()]));
  return Buffer.concat([Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]), trozo('IHDR', ihdr), trozo('IDAT', zlib.deflateSync(Buffer.concat(filas))), trozo('IEND', Buffer.alloc(0))]);
}

const son = { name: '', pan: 0, pitch: 100, volume: 90 };
const cmd = (code, ...parameters) => ({ code, indent: 0, parameters });
const cmd1 = (code, ...parameters) => ({ code, indent: 1, parameters });

function datos(mz) {
  const efecto = { characterIndex: 0, characterName: '', battlerName: '' };
  const lista = [
    cmd(101, '', 0, 0, 2, ...(mz ? ['Old Man'] : [])),
    cmd(401, 'Welcome to the forest, \\C[2]traveler\\C[0]. The road is'),
    cmd(401, 'long and the night is cold.'),
    cmd(101, '', 0, 0, 2, ...(mz ? ['Old Man'] : [])),
    cmd(401, 'Take this money, you will need it.'),
    cmd(125, 0, 0, 350),
    cmd(126, 1, 0, 0, 3),
    cmd(122, 1, 1, 0, 0, 7),
    cmd(121, 1, 1, 0),
    cmd(102, ['Thank you!', 'Leave me alone'], 1, 0, 2, 0),
    cmd(402, 0, 'Thank you!'),
    cmd1(101, '', 0, 0, 2, ...(mz ? ['Old Man'] : [])),
    cmd1(401, 'You are very kind.'),
    cmd1(0),
    cmd(402, 1, 'Leave me alone'),
    cmd1(0),
    cmd(404),
    cmd(123, 'A', 0),
    cmd(0),
  ];
  const cond = { actorId: 1, actorValid: false, itemId: 1, itemValid: false, selfSwitchCh: 'A', selfSwitchValid: false, switch1Id: 1, switch1Valid: false, switch2Id: 1, switch2Valid: false, variableId: 1, variableValid: false, variableValue: 0 };
  const pagina = extra => ({ conditions: { ...cond }, directionFix: false, image: { characterIndex: 0, characterName: '', direction: 2, pattern: 1, tileId: 0 }, list: [cmd(0)], moveFrequency: 3, moveRoute: { list: [{ code: 0, parameters: [] }], repeat: true, skippable: false, wait: false }, moveSpeed: 3, moveType: 0, priorityType: 0, stepAnime: false, through: false, trigger: 0, walkAnime: true, ...extra });
  const comun = { animationId: 0, consumable: true, damage: { critical: false, elementId: 0, formula: '0', type: 0, variance: 20 }, effects: [], hitType: 0, iconIndex: 0, itypeId: 1, note: '', occasion: 0, price: 50, repeats: 1, scope: 7, speed: 0, successRate: 100, tpGain: 0 };
  const equipo = { etypeId: 1, traits: [], iconIndex: 0, note: '', params: [0, 0, 0, 0, 0, 0, 0, 0], price: 100, animationId: 0 };
  const vehiculo = { bgm: son, characterIndex: 0, characterName: '', startMapId: 0, startX: 0, startY: 0 };
  return {
    Actors: [null, { id: 1, ...efecto, classId: 1, equips: [0, 0, 0, 0, 0], faceIndex: 0, faceName: '', traits: [], initialLevel: 1, maxLevel: 99, name: 'Harold', nickname: 'The Brave', note: '', profile: 'A young man who left his village.' }],
    Classes: [null, { id: 1, expParams: [30, 20, 30, 30], traits: [], learnings: [{ level: 1, note: '', skillId: 3 }], name: 'Hero', note: '', params: Array.from({ length: 8 }, (_, p) => Array.from({ length: 100 }, (_, l) => (p < 2 ? 400 : 20) + l * 5)) }],
    Skills: [null, ...['Attack', 'Guard', 'Healing Light'].map((name, i) => ({ ...comun, id: i + 1, name, description: i === 2 ? 'Restores the health of one ally.' : '', message1: ' uses %1!', message2: '', mpCost: 0, tpCost: 0, stypeId: 1, requiredWtypeId1: 0, requiredWtypeId2: 0 }))],
    Items: [null, { ...comun, id: 1, name: 'Healing Potion', description: 'A red potion that heals wounds.' }, { ...comun, id: 2, name: 'Rusty Key', description: 'It opens an old door.' }],
    Weapons: [null, { ...equipo, id: 1, name: 'Wooden Sword', description: 'Better than nothing.', wtypeId: 1 }],
    Armors: [null, { ...equipo, id: 1, name: 'Leather Shield', description: 'Smells like a cow.', atypeId: 1, etypeId: 2 }],
    Enemies: [null, { id: 1, actions: [{ conditionParam1: 0, conditionParam2: 0, conditionType: 0, rating: 5, skillId: 1 }], battlerHue: 0, battlerName: '', dropItems: [], exp: 5, traits: [], gold: 10, name: 'Angry Slime', note: '', params: [50, 0, 5, 5, 5, 5, 5, 5] }],
    Troops: [null, { id: 1, members: [{ enemyId: 1, x: 400, y: 300, hidden: false }], name: 'Slime*1', pages: [] }],
    States: [null, { id: 1, autoRemovalTiming: 0, chanceByDamage: 100, iconIndex: 0, maxTurns: 1, message1: ' has fallen!', message2: '', message3: '', message4: ' revives!', minTurns: 1, motion: 3, name: 'Knocked Out', note: '', overlay: 0, priority: 100, releaseByDamage: false, removeAtBattleEnd: false, removeByDamage: false, removeByRestriction: false, removeByWalking: false, restriction: 4, stepsToRemove: 100, traits: [] }],
    Animations: [null], CommonEvents: [null, { id: 1, list: [cmd(0)], name: '', switchId: 1, trigger: 0 }],
    Tilesets: [null, { id: 1, flags: Array(8192).fill(16), mode: 1, name: 'Forest', note: '', tilesetNames: ['', '', '', '', '', '', '', '', ''] }],
    MapInfos: [null, { id: 1, expanded: false, name: 'MAP001', order: 1, parentId: 0, scrollX: 0, scrollY: 0 }],
    Map001: {
      autoplayBgm: false, autoplayBgs: false, battleback1Name: '', battleback2Name: '', bgm: son, bgs: son, disableDashing: false, displayName: 'Whispering Forest', encounterList: [], encounterStep: 30, height: 13, width: 17, note: '', parallaxLoopX: false, parallaxLoopY: false, parallaxName: '', parallaxShow: true, parallaxSx: 0, parallaxSy: 0, scrollType: 0, specifyBattleback: false, tilesetId: 1,
      data: Array(17 * 13 * 6).fill(0),
      events: [null, { id: 1, name: 'EV001', note: '', x: 5, y: 5, pages: [pagina({ trigger: 3, list: lista }), pagina({ conditions: { ...cond, selfSwitchValid: true } })] }],
    },
    System: {
      airship: vehiculo, boat: vehiculo, ship: vehiculo, armorTypes: ['', 'Shield'], attackMotions: [{ type: 0, weaponImageId: 0 }], battleBgm: son, battleback1Name: '', battleback2Name: '', battlerHue: 0, battlerName: '', currencyUnit: 'G', defeatMe: son, editMapId: 1, elements: ['', 'Physical'], equipTypes: ['', 'Weapon', 'Shield', 'Head', 'Body', 'Accessory'], gameTitle: 'The Whispering Forest', gameoverMe: son, locale: 'en_US', magicSkills: [1], menuCommands: [true, true, true, true, true, true], optDisplayTp: false, optDrawTitle: true, optExtraExp: false, optFloorDeath: false, optFollowers: false, optSideView: false, optSlipDeath: false, optTransparent: true, partyMembers: [1], skillTypes: ['', 'Magic'], sounds: Array(24).fill(son), startMapId: 1, startX: 8, startY: 6, switches: ['', 'Met the old man'], testBattlers: [], testTroopId: 1, title1Name: '', title2Name: '', titleBgm: son, variables: ['', 'Friendship'], versionId: 1, victoryMe: son, weaponTypes: ['', 'Sword'], windowTone: [0, 0, 0, 0],
      ...(mz ? { advanced: { gameId: 1, screenWidth: 816, screenHeight: 624, uiAreaWidth: 816, uiAreaHeight: 624, numberFontFilename: '', fallbackFonts: 'Verdana', fontSize: 26, mainFontFilename: '', windowOpacity: 192 } } : {}),
      terms: {
        basic: ['Level', 'Lv', 'HP', 'HP', 'MP', 'MP', 'TP', 'TP', 'EXP', 'EXP'],
        commands: ['Fight', 'Escape', 'Attack', 'Guard', 'Item', 'Skill', 'Equip', 'Status', 'Formation', 'Save', 'Game End', 'Options', 'Weapon', 'Armor', 'Key Item', 'Equip', 'Optimize', 'Clear', 'New Game', 'Continue', null, 'To Title', 'Cancel', null, 'Buy', 'Sell'],
        params: ['Max HP', 'Max MP', 'Attack', 'Defense', 'M.Attack', 'M.Defense', 'Agility', 'Luck', 'Hit', 'Evasion'],
        messages: { alwaysDash: 'Always Dash', commandRemember: 'Command Remember', bgmVolume: 'BGM Volume', bgsVolume: 'BGS Volume', meVolume: 'ME Volume', seVolume: 'SE Volume', possession: 'Possession', expTotal: 'Current %1', expNext: 'To Next %1', saveMessage: 'Save to which file?', loadMessage: 'Load which file?', file: 'File', partyName: "%1's Party", emerge: '%1 emerged!', victory: '%1 was victorious!', defeat: '%1 was defeated.' },
      },
    },
  };
}

/** Escribe data/, imágenes y carpetas vacías en `raiz` (la carpeta que tiene data/). */
function escribir(raiz, mz) {
  for (const d of ['data', 'save', 'img/system', 'audio/bgm', 'js/plugins', 'fonts']) fs.mkdirSync(path.join(raiz, d), { recursive: true });
  for (const [n, v] of Object.entries(datos(mz))) fs.writeFileSync(path.join(raiz, 'data', n + '.json'), JSON.stringify(v));
  for (const [n, w, h] of [['Window', 192, 192], ['IconSet', 512, 640], ['Balloon', 384, 720], ['Shadow1', 48, 48], ['Shadow2', 144, 96], ['Damage', 320, 240], ['States', 768, 960], ['Weapons1', 576, 384], ['Weapons2', 576, 384], ['Weapons3', 576, 384], ['ButtonSet', 480, 96], ['Loading', 96, 96]])
    fs.writeFileSync(path.join(raiz, 'img/system', n + '.png'), png(w, h, (x, y) => n !== 'Window' ? [0, 0, 0, 0] : x < 96 && y < 96 ? [24, 32, 72, 255] : [255, 255, 255, 255]));
}

/** RPG Maker MV jugable: motor libre + ejecutor NW.js (nw/ = carpeta descomprimida) + testigo. */
function crearMV(dir, { core, nw, letra }) {
  const www = path.join(dir, 'www');
  if (nw) fs.cpSync(nw, dir, { recursive: true });
  if (nw) for (const [a, b] of [['nw.exe', 'Game.exe'], ['nw', 'Game']]) if (fs.existsSync(path.join(dir, a))) fs.renameSync(path.join(dir, a), path.join(dir, b));
  escribir(www, false);
  fs.cpSync(path.join(core, 'js/libs'), path.join(www, 'js/libs'), { recursive: true });
  for (const n of ['core', 'managers', 'objects', 'scenes', 'sprites', 'windows'])
    fs.writeFileSync(path.join(www, `js/rpg_${n}.js`), JSON.parse(fs.readFileSync(path.join(core, `rpg_${n}.json`))).map(f => fs.readFileSync(path.join(core, f), 'utf8')).join('\n'));
  fs.copyFileSync(path.join(core, 'js/main.js'), path.join(www, 'js/main.js'));
  fs.copyFileSync(path.join(core, 'template/index.html'), path.join(www, 'index.html'));
  fs.copyFileSync(letra, path.join(www, 'fonts/letra.ttf'));
  fs.writeFileSync(path.join(www, 'fonts/gamefont.css'), '@font-face{font-family:GameFont;src:url("letra.ttf")}');
  fs.copyFileSync(path.join(__dirname, 'Testigo.js'), path.join(www, 'js/plugins/Testigo.js'));
  fs.writeFileSync(path.join(www, 'js/plugins.js'), 'var $plugins =\n[\n{"name":"Testigo","status":true,"description":"Anota lo que se ve","parameters":{}}\n];\n');
  fs.writeFileSync(path.join(dir, 'package.json'), JSON.stringify({ name: 'elbosque', main: 'www/index.html', 'js-flags': '--expose-gc', window: { title: '', toolbar: false, width: 816, height: 624, icon: '' } }));
}

/** RPG Maker MZ: datos, partida y nombres de archivo del motor (sin su código, que no es libre). */
function crearMZ(dir) {
  escribir(dir, true);
  fs.writeFileSync(path.join(dir, 'js/rmmz_core.js'), '// Aquí iría el motor de MZ (no es libre).\n');
  fs.writeFileSync(path.join(dir, 'js/rmmz_managers.js'), '//\n');
  fs.writeFileSync(path.join(dir, 'js/plugins.js'), 'var $plugins =\n[\n];\n');
  fs.writeFileSync(path.join(dir, 'index.html'), '<!DOCTYPE html><title>MZ</title>');
  fs.writeFileSync(path.join(dir, 'Game.exe'), 'MZ de mentira');
  const partida = { system: { '@': 'Game_System' }, party: { '@': 'Game_Party', _gold: 350, _items: { 1: 3 }, _weapons: {}, _armors: {}, _actors: [1] }, actors: { '@': 'Game_Actors', _data: [null, { '@': 'Game_Actor', _actorId: 1, _name: 'Harold', _level: 1, _hp: 400, _mp: 400, _exp: { 1: 0 }, _classId: 1, _skills: [3] }] }, variables: { '@': 'Game_Variables', _data: [null, 7] }, switches: { '@': 'Game_Switches', _data: [null, true] } };
  const cerrar = o => Buffer.from(zlib.deflateSync(JSON.stringify(o), { level: 1 }).toString('latin1'), 'utf8');
  fs.writeFileSync(path.join(dir, 'save/file1.rmmzsave'), cerrar(partida));
  fs.writeFileSync(path.join(dir, 'save/global.rmmzsave'), cerrar([null, { title: 'The Whispering Forest' }]));
}
const leerMZ = f => JSON.parse(zlib.inflateSync(Buffer.from(fs.readFileSync(f, 'utf8'), 'latin1')));
module.exports = { crearMV, crearMZ, leerMZ };
