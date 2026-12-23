// Consigue y arma los juegos de muestra. Nada de esto va dentro del repositorio: se baja al probar.
// Uso: node preparar.js <carpeta de descargas> <carpeta de muestras>
// Si algo no se puede bajar, ese juego queda como «no se pudo probar» y los demás siguen. CAZU
//   MV      motor libre de MV (rpgtkoolmv/corescript, MIT) + NW.js (MIT) + nuestra historia.
//   MZ      nuestra historia con los archivos de MZ (sin motor: no es libre).
//   XP/VX/Ace  nuestra historia + mkxp-z (GPL), que hace de Game.exe.
//   Ren'Py  «The Question», el juego de ejemplo oficial (MIT), como lo recibe un jugador (compilado).
//   Unity   Daggerfall Unity (MIT), sin los datos del Daggerfall original: abre en su pantalla de configuración.
const fs = require('fs'), path = require('path'), crypto = require('crypto'), { execFileSync } = require('child_process');
const { crearMV, crearMZ } = require('./muestras/rpgmv.js');
const [BAJADAS, MUESTRAS] = process.argv.slice(2).map(p => path.resolve(p)), WIN = process.platform === 'win32';
const F = require('./fuentes.json');
fs.mkdirSync(BAJADAS, { recursive: true }); fs.mkdirSync(MUESTRAS, { recursive: true });
// El tar de Windows abre .zip; el que trae Git, no.
const TAR = 'C:\\Windows\\System32\\tar.exe';
const corre = (c, a, o = {}) => execFileSync(c, a, { stdio: ['ignore', 'ignore', 'inherit'], ...o });

/** Baja (una sola vez), comprueba la huella y descomprime. Devuelve la carpeta. */
function traer({ url, sha256 }, carpeta) {
  const zip = path.join(BAJADAS, carpeta + '.zip'), dir = path.join(BAJADAS, carpeta);
  if (!fs.existsSync(zip)) corre('curl', ['-fsSL', '--retry', '3', '-o', zip, url]);
  const h = crypto.createHash('sha256').update(fs.readFileSync(zip)).digest('hex');
  if (!sha256) console.log(`  (${carpeta}: huella sin fijar en fuentes.json: ${h})`);
  else if (h !== sha256) { fs.rmSync(zip); throw Error(`la descarga no es la esperada (${h})`); }
  if (!fs.existsSync(dir)) { fs.mkdirSync(dir); WIN ? corre(TAR, ['-xf', zip, '-C', dir]) : corre('unzip', ['-q', zip, '-d', dir]); }
  return dir;
}
/** Si el zip trae una sola carpeta, entra en ella. */
const entrar = d => { const l = fs.readdirSync(d); return l.length === 1 && fs.statSync(path.join(d, l[0])).isDirectory() ? path.join(d, l[0]) : d; };

const armar = {
  mv(dir) {
    const core = path.join(BAJADAS, 'corescript');
    if (!fs.existsSync(core)) { corre('git', ['clone', '-q', F.corescript.url, core]); corre('git', ['-C', core, 'checkout', '-q', F.corescript.commit]); }
    crearMV(dir, { core, nw: WIN && entrar(traer(F.nwjs, 'nwjs')), letra: WIN ? 'C:\\Windows\\Fonts\\arial.ttf' : '/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf' });
  },
  mz: crearMZ,
  renpy(dir) {
    const sdk = entrar(traer(F.renpy, 'renpy')), py = path.join(sdk, 'lib', WIN ? 'py3-windows-x86_64/python.exe' : 'py3-linux-x86_64/python');
    const r = (...a) => corre(py, [path.join(sdk, 'renpy.py'), ...a], { cwd: sdk, env: { ...process.env, SDL_VIDEODRIVER: 'dummy', SDL_AUDIODRIVER: 'dummy' } });
    const sal = path.join(BAJADAS, 'renpy_salida'); fs.rmSync(sal, { recursive: true, force: true });
    r('launcher', 'distribute', 'the_question', '--package', 'pc', '--destination', sal);
    const zip = fs.readdirSync(sal).find(f => f.endsWith('.zip'));
    WIN ? corre(TAR, ['-xf', path.join(sal, zip), '-C', sal]) : corre('unzip', ['-q', path.join(sal, zip), '-d', sal]);
    fs.cpSync(path.join(sal, fs.readdirSync(sal).find(f => !f.endsWith('.zip'))), dir, { recursive: true });
    fs.copyFileSync(path.join(__dirname, 'muestras/testigo_rex.rpy'), path.join(dir, 'game/testigo_rex.rpy'));
    r(dir, 'compile');
    // Como en casi todos los juegos publicados: solo los guiones compilados.
    for (const f of fs.readdirSync(path.join(dir, 'game'))) if (f.endsWith('.rpy')) fs.rmSync(path.join(dir, 'game', f));
  },
  unity(dir) { if (!WIN) throw Error('solo en Windows'); fs.cpSync(entrar(traer(F.unity, 'unity')), dir, { recursive: true }); },
};
for (const m of ['ace', 'vx', 'xp']) armar[m] = dir => {
  corre('ruby', [path.join(__dirname, 'muestras/viejos.rb'), m, dir]);
  if (!WIN) return;
  const mk = process.env.MKXPZ;
  if (!mk || !fs.existsSync(mk)) { console.log('  (sin mkxp-z: se prueba todo menos abrirlo)'); return; }
  fs.cpSync(mk, dir, { recursive: true, force: false });
  const exe = fs.readdirSync(dir).find(f => /^mkxp-z.*\.exe$/i.test(f));
  if (exe) fs.renameSync(path.join(dir, exe), path.join(dir, 'Game.exe'));
  fs.writeFileSync(path.join(dir, 'mkxp.json'), JSON.stringify({ rgssVersion: { xp: 1, vx: 2, ace: 3 }[m], gameFolder: '.', fullscreen: false }));
};

for (const [id, f] of Object.entries(armar)) {
  const dir = path.join(MUESTRAS, id); fs.rmSync(dir, { recursive: true, force: true });
  try { f(dir); console.log('✓ ' + id); } catch (e) { fs.rmSync(dir, { recursive: true, force: true }); console.log(`– ${id}: ${e.message}`); }
}
