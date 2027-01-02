// Traducir lo que sale en pantalla, de verdad: abre una ventana con texto, pulsa los atajos y mira
// que el texto llegue al traductor y que los carteles salgan y se quiten. Solo Windows. CAZU
const { spawn, execFileSync } = require('child_process'), path = require('path');
const S = ms => new Promise(r => setTimeout(r, ms));
const ps = c => execFileSync('powershell', ['-NoProfile', '-Command', c], { encoding: 'utf8' }).trim();
const API = `Add-Type -Name U -Namespace R -MemberDefinition '[DllImport("user32.dll", CharSet=CharSet.Unicode)] public static extern IntPtr FindWindow(string c, IntPtr t); [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr h); [DllImport("user32.dll")] public static extern void keybd_event(byte k, byte s, int f, int e);';`;
const carteles = () => ps(`${API} [R.U]::IsWindowVisible([R.U]::FindWindow('REXCarteles', [IntPtr]::Zero))`) === 'True';
const alt = (tecla, titulo) => ps(`${API} [void](New-Object -ComObject WScript.Shell).AppActivate('${titulo}'); Start-Sleep -Milliseconds 400; [R.U]::keybd_event(18,0,0,0); [R.U]::keybd_event(${tecla.charCodeAt(0)},0,0,0); [R.U]::keybd_event(${tecla.charCodeAt(0)},0,2,0); [R.U]::keybd_event(18,0,2,0)`);

/** Devuelve '' si todo salió bien, o qué falló. */
module.exports = async (rex, t, foto) => {
  const TITULO = 'Juego de prueba', nota = [];
  const e = await rex.orden('pantalla_estado');
  if (!e.lectores.includes('en')) return 'este Windows no tiene el lector de inglés';
  const juego = spawn('powershell', ['-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', path.join(__dirname, '..', 'pantalla', 'ventana.ps1'),
    '-Titulo', TITULO, '-Texto', 'The old lighthouse keeper never came back.', '-Texto2', 'Something is moving under the frozen lake.', '-Segundos', '40'], { stdio: 'ignore' });
  const hasta = async (f, s) => { for (let i = 0; i < s * 2; i++) { if (await f()) return true; await S(500); } return false; };
  try {
    await S(6000);
    const a = (c, n) => ({ ctrl: false, alt: true, shift: false, c, n });
    await rex.orden('pantalla_encender', { cfg: { proveedor: t.cfg, origen: 'en', destino: 'es', atajos: { ahora: a(84, 'Alt+T'), auto: a(89, 'Alt+Y'), zona: a(90, 'Alt+Z') } } });
    let antes = t.servidor.pedidos;
    alt('T', TITULO);
    if (!await hasta(() => t.servidor.pedidos > antes, 15)) return 'Alt+T no mandó el texto al traductor';
    if (!await hasta(carteles, 5)) return 'Alt+T no puso los carteles';
    foto('pantalla_juego');
    alt('T', TITULO);
    if (!await hasta(() => !carteles(), 5)) return 'el segundo Alt+T no quitó los carteles';
    nota.push('Alt+T pone y quita');
    antes = t.servidor.pedidos;
    alt('Y', TITULO); // el primer texto ya está en la memoria; al cambiar tiene que pedir el nuevo solo
    if (!await hasta(() => t.servidor.pedidos > antes, 60)) return 'el automático no tradujo el texto nuevo';
    if (!await hasta(carteles, 5)) return 'el automático no puso los carteles';
    nota.push('automático traduce lo nuevo');
    juego.kill();
    if (!await hasta(() => !carteles(), 8)) return 'los carteles se quedaron tras cerrar el juego';
    if (!await hasta(async () => !(await rex.orden('pantalla_estado')).auto, 5)) return 'el automático siguió encendido sin juego';
    await rex.orden('pantalla_apagar');
    if ((await rex.orden('pantalla_estado')).encendido) return 'no se apagó';
    console.log('  ' + nota.join(' · '));
    return '';
  } catch (x) { return x.message; } finally { juego.kill(); await rex.orden('pantalla_apagar').catch(() => {}); }
};
module.exports.ayudas = { ps, API, alt };
