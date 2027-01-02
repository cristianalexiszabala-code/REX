// Subtítulos de voces, de verdad: baja el modelo de inglés con REX, abre una ventana que repite una voz de Windows,
// pulsa Alt+V y mira que lo dicho llegue al traductor, que salga el subtítulo y que se quite al cerrar. Después baja
// la voz del doblaje y comprueba que dice una frase y que el volumen del juego queda como estaba. Solo Windows. CAZU
const { spawn } = require('child_process'), path = require('path'), os = require('os'), fs = require('fs');
const { ps, API, alt } = require('./pantalla.js').ayudas;
const S = ms => new Promise(r => setTimeout(r, ms));
const subtitulo = () => ps(`${API} [R.U]::IsWindowVisible([R.U]::FindWindow('REXSubtitulos', [IntPtr]::Zero))`) === 'True';

/** Devuelve '' si todo salió bien, o qué falló. */
module.exports = async (rex, t, foto) => {
  const TITULO = 'Juego con voces', wav = path.join(os.tmpdir(), 'rex_voces.wav');
  // Una voz de las que trae Windows, con un silencio al final para que la frase termine antes de repetirse.
  ps(`Add-Type -AssemblyName System.Speech; $s = New-Object System.Speech.Synthesis.SpeechSynthesizer; $s.SelectVoiceByHints('NotSet', 'NotSet', 0, [Globalization.CultureInfo]'en-US');
    $s.SetOutputToWaveFile('${wav}'); $p = New-Object System.Speech.Synthesis.PromptBuilder; $p.AppendText('The demon king has awakened again, and nobody in the village believes me.'); $p.AppendBreak([TimeSpan]::FromSeconds(2)); $s.Speak($p); $s.Dispose()`);
  let juego;
  const hasta = async (f, s) => { for (let i = 0; i < s * 2; i++) { if (await f()) return true; await S(500); } return false; };
  try {
    let e = await rex.orden('voces_estado');
    if (!e.modelos.en) await rex.orden('voces_descargar', { idioma: 'en' });
    e = await rex.orden('voces_estado');
    if (!e.modelos.en) return 'el modelo de inglés no quedó instalado';
    juego = spawn('powershell', ['-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', path.join(__dirname, '..', 'pantalla', 'suena.ps1'), '-Titulo', TITULO, '-Wav', wav], { stdio: 'ignore' });
    await S(6000);
    const atajo = { ctrl: false, alt: true, shift: false, c: 86, n: 'Alt+V' };
    await rex.orden('voces_encender', { cfg: { proveedor: t.cfg, origen: 'en', destino: 'es', atajo, arriba: false, original: true } });
    const antes = t.servidor.lineas.length;
    alt('V', TITULO);
    const dicho = () => t.servidor.lineas.slice(antes).join(' · ');
    if (!await hasta(() => /demon|village/i.test(dicho()), 40)) return 'al traductor no llegó lo que dice la voz: «' + dicho() + '»';
    console.log('  Se oyó: ' + dicho());
    // Con la memoria de traducción, la frase repetida vuelve a salir: basta pillar el subtítulo a la vista.
    if (!await hasta(subtitulo, 20)) return 'no salió el subtítulo';
    foto('voces_juego');
    juego.kill();
    if (!await hasta(() => !subtitulo(), 10)) return 'el subtítulo se quedó tras cerrar el juego';
    if (!await hasta(async () => !(await rex.orden('voces_estado')).viendo, 5)) return 'siguió oyendo sin juego';
    await rex.orden('voces_apagar');
    if ((await rex.orden('voces_estado')).encendido) return 'no se apagó';

    // Doblaje: baja la voz, la dice por el altavoz con el juego más bajito y, al apagar, no queda nada apuntado.
    if (!(await rex.orden('voces_estado')).modelos.doblaje) await rex.orden('voces_descargar', { idioma: 'doblaje' });
    if (!(await rex.orden('voces_estado')).modelos.doblaje) return 'la voz del doblaje no quedó instalada';
    juego = spawn('powershell', ['-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', path.join(__dirname, '..', 'pantalla', 'suena.ps1'), '-Titulo', TITULO, '-Wav', wav], { stdio: 'ignore' });
    await S(6000);
    const antesDoblar = (await rex.orden('voces_estado')).dobladas;
    await rex.orden('voces_encender', { cfg: { proveedor: t.cfg, origen: 'en', destino: 'es', atajo, arriba: false, original: false, doblar: true, voz: 'auto', juego: 30, sin_subtitulos: false } });
    alt('V', TITULO);
    if (!await hasta(async () => (await rex.orden('voces_estado')).dobladas > antesDoblar, 90)) return 'no dobló ninguna frase';
    console.log('  Dobló una frase.');
    await rex.orden('voces_apagar');
    const libro = path.join(process.env.APPDATA, require('../../src-tauri/tauri.conf.json').identifier, 'volumen_juegos.txt');
    if (!await hasta(() => !fs.existsSync(libro), 10)) return 'quedó apuntado el volumen del juego: ' + fs.readFileSync(libro, 'utf8');
    return '';
  } catch (x) { return x.message; } finally { juego?.kill(); await rex.orden('voces_apagar').catch(() => {}); }
};
