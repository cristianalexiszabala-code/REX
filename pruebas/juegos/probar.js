// Prueba REX de verdad con juegos de muestra y escribe un informe fácil de leer.
// Uso: node probar.js <rex(.exe)> <carpeta de muestras> <carpeta de salida> [juego …]
// Las muestras las prepara preparar.js. Firmado: CAZU
//
// Por cada juego: reconocerlo → agregarlo → abrirlo → traducirlo → cambiar el dinero de la partida →
// poner el menú de trucos → abrirlo otra vez y mirar lo que sale DENTRO del juego → deshacer todo
// y comprobar, archivo por archivo, que quedó como estaba.
const fs = require('fs'), os = require('os'), path = require('path'), crypto = require('crypto'), { execFileSync } = require('child_process');
const abrirRex = require('./ventana.js'), falso = require('./traductor_falso.js'), informe = require('./informe.js');
const WIN = process.platform === 'win32', S = ms => new Promise(r => setTimeout(r, ms));
const [, , EXE, MUESTRAS, SALIDA, ...SOLO] = process.argv;
if (!process.env.CI && !process.env.REX_PRUEBA_AQUI) { console.error('Esta prueba usa la biblioteca de REX de este equipo. Para correrla aquí a propósito: REX_PRUEBA_AQUI=1'); process.exit(2); }
fs.mkdirSync(SALIDA, { recursive: true });

const ORO = 987654;
const JUEGOS = [
  { id: 'mv', nombre: 'RPG Maker MV', motor: /^RPG Maker MV$/, abre: true, partida: /^file1\.rpgsave$/, menu: true },
  { id: 'mz', nombre: 'RPG Maker MZ', motor: /^RPG Maker MZ$/, abre: false, porque: 'su motor no es libre y no se puede bajar', partida: /^file1\.rmmzsave$/, menu: true },
  { id: 'ace', nombre: 'RPG Maker VX Ace', motor: /VX Ace/, abre: true, ruby: true, partida: /^Save01\.rvdata2$/i },
  { id: 'vx', nombre: 'RPG Maker VX', motor: /VX$/, abre: true, ruby: true, partida: /^Save1\.rvdata$/i },
  { id: 'xp', nombre: 'RPG Maker XP', motor: /XP/, abre: true, ruby: true, partida: /^Save1\.rxdata$/i },
  { id: 'renpy', nombre: "Ren'Py", motor: /Ren'Py/, abre: true, menu: true },
  { id: 'unity', nombre: 'Unity', motor: /^Unity/, abre: true, unity: true },
];

const archivos = (d, r = '') => fs.readdirSync(path.join(d, r), { withFileTypes: true }).flatMap(e => e.isDirectory() ? archivos(d, path.join(r, e.name)) : [path.join(r, e.name).replace(/\\/g, '/')]);
// Lo que el propio juego escribe al jugar no cuenta como «cambio de REX».
const DEL_JUEGO = /^testigo\.jsonl$|(^|\/)(saves?|cache|__pycache__|rex_copias|User Data)\/|^(log|traceback|errors)\.txt$|^Save\d+\.r[xv]data2?$|output_log|Player\.log|\.log$/i;
const foto = d => new Map(archivos(d).filter(f => !DEL_JUEGO.test(f)).map(f => [f, crypto.createHash('sha1').update(fs.readFileSync(path.join(d, f))).digest('hex')]));
const diferencias = (a, b) => [...[...b.keys()].filter(f => !a.has(f)).map(f => 'sobra ' + f), ...[...a.keys()].filter(f => !b.has(f)).map(f => 'falta ' + f), ...[...a].filter(([f, h]) => b.has(f) && b.get(f) !== h).map(([f]) => 'cambió ' + f)];
const plano = t => String(t).replace(/\s+/g, ' ').trim();

function procesos(dir) {
  try {
    if (WIN) return execFileSync('powershell', ['-NoProfile', '-Command', `Get-Process | Where-Object { $_.Path -and $_.Path.StartsWith('${dir.replace(/'/g, "''")}\\') } | ForEach-Object Id`], { encoding: 'utf8' }).split(/\s+/).filter(Boolean);
    return fs.readdirSync('/proc').filter(p => /^\d+$/.test(p) && (() => { try { return fs.readlinkSync(`/proc/${p}/exe`).startsWith(dir + '/'); } catch { return false; } })());
  } catch { return []; }
}
/** Veces que REX se puso a descansar porque un juego lo tapaba (una por partida). */
function reposos() {
  const f = path.join(process.env.LOCALAPPDATA || '', 'com.cazu.rex', 'logs', 'rex.log');
  return WIN && fs.existsSync(f) ? fs.readFileSync(f, 'utf8').split('REX en reposo mientras juegas').length - 1 : 0;
}
function pantalla(f) {
  if (!WIN) return;
  try { execFileSync('powershell', ['-NoProfile', '-Command', `Add-Type -AssemblyName System.Drawing,System.Windows.Forms; $r=[Windows.Forms.Screen]::PrimaryScreen.Bounds; $b=New-Object Drawing.Bitmap $r.Width,$r.Height; [Drawing.Graphics]::FromImage($b).CopyFromScreen(0,0,0,0,$b.Size); $b.Save('${f}')`]); } catch { /* sin foto */ }
}

(async () => {
  const t = await falso.arrancar();
  const inicio = Date.now();
  const rex = await abrirRex(path.resolve(EXE), path.join(SALIDA, 'rex_salida.txt'));
  const version = await rex.js('return await window.__TAURI__.app.getVersion()').catch(() => '?');
  await rex.js(`window.__fin=null;window.__err=[];addEventListener('error',e=>__err.push(String(e.message)));
    await window.__TAURI__.event.listen('traduccion-progreso',e=>{if(e.payload.terminado)window.__fin=e.payload})`);
  const resultados = [];

  for (const J of JUEGOS.filter(j => !SOLO.length || SOLO.includes(j.id))) {
    const R = { id: J.id, nombre: J.nombre, pasos: [], fotos: [] }; resultados.push(R);
    const base = path.join(path.resolve(MUESTRAS), J.id);
    if (!fs.existsSync(base)) { R.pasos.push({ paso: 'reconocer', estado: 'no', nota: 'No se pudo conseguir el juego de muestra esta vez.' }); continue; }
    const dir = path.join(path.resolve(SALIDA), 'juegos', J.id === 'renpy' ? 'The Question' : 'El bosque ' + J.id);
    fs.rmSync(dir, { recursive: true, force: true }); fs.cpSync(base, dir, { recursive: true });
    const testigo = path.join(dir, 'testigo.jsonl');
    const visto = () => fs.existsSync(testigo) ? fs.readFileSync(testigo, 'utf8').split('\n').filter(Boolean).map(l => JSON.parse(l)) : [];
    const de = (v, q) => v.filter(x => x.que === q).map(x => x.valor);
    /** Corre un paso. La función devuelve la nota; si lanza un error, el paso falla. {no} = no se pudo probar. */
    const paso = async (id, f) => {
      const t0 = Date.now(); let r;
      try { const n = await f(); r = n && n.no ? { estado: 'no', nota: n.no } : { estado: 'bien', nota: n || '' }; } catch (e) { r = { estado: 'mal', nota: String(e.message || e) }; }
      R.pasos.push({ paso: id, ...r, ms: Date.now() - t0 });
      console.log(`${{ bien: '✓', mal: '✗', no: '–' }[r.estado]} ${J.nombre} · ${id}: ${r.nota}`);
      return r.estado === 'bien';
    };
    const exige = (c, m) => { if (!c) throw Error(m); };
    let ficha;
    /** Abre el juego desde REX, espera a que el testigo diga «listo», toma una foto y lo cierra. */
    const jugar = async (nombre, segundos = 240) => { // acaba en cuanto el testigo dice «listo»: el tope solo cuenta si el equipo de GitHub va lento
      fs.rmSync(testigo, { force: true });
      for (let i = 0; ; i++) {
        try { await rex.orden('juego_lanzar', { id: ficha.id }); break; }
        catch (e) { if (!/ya está abierto/.test(e.message) || i > 75) throw e; await S(1000); }
      }
      const t0 = Date.now(), antes = reposos(); let f = false, calmado = false;
      const cuanto = q => console.log(`  ${q}: ${Math.round((Date.now() - t0) / 1000)} s`);
      while (Date.now() - t0 < segundos * 1000) {
        await S(500);
        const v = visto();
        if (!f && (J.unity ? Date.now() - t0 > segundos * 900 : de(v, 'dialogo').length > 0 || de(v, 'listo').length)) { f = true; const a = path.join(SALIDA, `${J.id}_${nombre}.png`); pantalla(a); if (fs.existsSync(a)) R.fotos.push(path.basename(a)); }
        if (de(v, 'listo').length) break;
        if (de(v, 'cargada')[0] === false) break;
        if (Date.now() - t0 > 8000) {
          const ps = procesos(dir); if (!ps.length) break;
          // Sin tarjeta gráfica, Unity se come el procesador y cada consulta a Windows tarda medio minuto: se le baja la prioridad y se mira menos.
          if (J.unity) { if (!calmado) { calmado = true; for (const p of ps) try { os.setPriority(+p, os.constants.priority.PRIORITY_BELOW_NORMAL); } catch { /* ya */ } cuanto('Unity abierto'); } await S(4000); }
        }
      }
      const v = visto(), vivo = procesos(dir);
      // Con el juego a pantalla completa la página de REX está suspendida: contesta al cerrarlo, y si no despierta es un fallo.
      const pregunta = rex.orden('juego_abierto_en', { carpeta: dir }); pregunta.catch(() => {});
      const DUERME = {}, primera = await Promise.race([pregunta.catch(() => DUERME), S(30000).then(() => DUERME)]);
      const abierto = primera === DUERME ? reposos() > antes : primera; cuanto(primera === DUERME ? `REX no contesta (${abierto ? 'en reposo' : 'sin motivo'})` : 'REX respondió');
      for (const p of vivo) try { WIN ? execFileSync('taskkill', ['/PID', p], { stdio: 'ignore' }) : process.kill(+p, 'SIGTERM'); } catch { /* ya */ }
      for (const t1 = Date.now(); Date.now() - t1 < 5000 && procesos(dir).length;) await S(500); // por reloj: cada consulta puede tardar mucho
      for (const p of procesos(dir)) try { WIN ? execFileSync('taskkill', ['/F', '/T', '/PID', p], { stdio: 'ignore' }) : process.kill(+p, 'SIGKILL'); } catch { /* ya */ }
      await S(1000); cuanto(nombre + ', cerrado');
      if (primera === DUERME) { 
        // La marca prueba que es la misma página: ni se recargó ni quedó en blanco.
        let bien = false;
        for (const t1 = Date.now(); !bien && Date.now() - t1 < 120000;) bien = await Promise.race([rex.js('return Array.isArray(window.__err) && document.visibilityState').catch(() => false), S(20000).then(() => false)]) || (await S(1000), false);
        exige(bien, 'REX no despertó al cerrar el juego.'); cuanto(`REX despertó (${bien})`);
      }
      exige(vivo.length, 'El juego se cerró solo.' + (de(v, 'error')[0] ? ' Dijo: ' + de(v, 'error')[0] : ''));
      exige(abierto, 'El juego estaba abierto y REX no se dio cuenta.');
      exige(de(v, 'cargada')[0] !== false, 'El juego rechazó la partida que cambió REX.');
      if (!J.unity) { exige(!de(v, 'error').length, 'El juego dio un error: ' + de(v, 'error')[0]); exige(de(v, 'listo').length, 'El juego abrió, pero no llegó a mostrar la historia. Se quedó en: ' + (v.map(x => x.que).join(' › ') || 'nada') + '. ' + JSON.stringify(de(v, 'parado'))); }
      return v;
    };

    // XP/VX/Ace sin ventana: Ruby (el lenguaje de esos juegos) corre el guion con los datos que dejó REX.
    const sinVentana = () => {
      fs.rmSync(testigo, { force: true });
      execFileSync('ruby', ['-EUTF-8:UTF-8', path.join(__dirname, 'muestras/jugar_viejos.rb'), dir], { timeout: 30000, stdio: ['ignore', 'ignore', 'pipe'] });
      const v = visto(); exige(!de(v, 'error').length, 'El juego dio un error: ' + de(v, 'error')[0]); return v;
    };
    let mirar = jugar;
    const original = foto(dir);
    const orig = {};
    if (!await paso('reconocer', async () => {
      const d = await rex.orden('detectar_motor', { carpeta: dir });
      const m = d.resultados[0]?.motor;
      exige(m && J.motor.test(m), m ? `Dijo que es «${m}».` : 'No supo qué motor es.');
      ficha = await rex.orden('biblioteca_agregar', { carpeta: dir });
      return `Lo reconoce como «${m}».`;
    })) continue;

    // Analizar puede pedir permiso (Unity) o que se abra el juego una vez (Ren'Py compilado, Unity).
    const analizar = () => rex.orden('traduccion_analizar', { carpeta: dir, origen: 'en', destino: 'es', instalar: true });
    const primero = await analizar().then(a => ({ a }), e => ({ e: e.message }));
    let abrio = false;
    if (J.abre) abrio = await paso('abrir', async () => {
      const solo = J.ruby && !ficha.exe;
      if (solo) { const v = sinVentana(); mirar = sinVentana; orig.dialogos = de(v, 'dialogo'); orig.opciones = de(v, 'opciones'); return { no: 'No hay un Game.exe libre para esta prueba; lo demás se revisa corriendo la historia sin ventana.' }; }
      if (!WIN && !/\.sh$/.test(ficha.exe || '')) return { no: 'Este juego solo abre en Windows.' };
      exige(ficha.exe, 'REX no encontró con qué abrirlo.');
      const v = await jugar('original', J.unity ? 150 : undefined);
      orig.dialogos = de(v, 'dialogo'); orig.opciones = de(v, 'opciones'); orig.oro = de(v, 'estado')[0]?.oro;
      return J.unity ? 'Abre desde REX y se cierra bien.' : `Abre, se juega solo (${orig.dialogos.length} diálogos) y se cierra bien.`;
    }); else R.pasos.push({ paso: 'abrir', estado: 'no', nota: 'No se abre: ' + J.porque + '.' });

    const tradujo = await paso('traducir', async () => {
      let nota = '';
      if (J.unity) {
        const log = fs.existsSync(path.join(dir, 'BepInEx/LogOutput.log')) ? fs.readFileSync(path.join(dir, 'BepInEx/LogOutput.log'), 'utf8') : '';
        exige(/XUnity\.AutoTranslator|XUnity Auto Translator/.test(log) && /startup complete/i.test(log), 'El traductor no se cargó dentro del juego.');
        nota = ' El traductor en vivo se cargó dentro del juego.';
        const auto = path.join(dir, 'BepInEx/Translation/es/Text/_AutoGeneratedTranslations.txt');
        if (!await analizar().catch(() => null)) { // este juego dibuja sus letras a su manera: se ponen dos textos a mano
          fs.mkdirSync(path.dirname(auto), { recursive: true }); fs.appendFileSync(auto, 'New Game=New Game\r\nWelcome to the forest, traveler.=Welcome to the forest, traveler.\r\n');
          nota += ' No mostró textos que se puedan leer, así que se usaron dos de muestra.';
        }
      }
      const a = primero.a && primero.a.unicas ? primero.a : await analizar();
      exige(a.unicas > 0, 'No encontró textos.');
      const desde = t.servidor.lineas.length;
      await rex.js('window.__fin=null');
      await rex.orden('traduccion_iniciar', { carpeta: dir, cfg: t.cfg, origen: 'en', destino: 'es' });
      let f; for (let i = 0; i < 600 && !(f = await rex.js('return window.__fin')); i++) await S(200);
      exige(f, 'La traducción no terminó en dos minutos.');
      // «日本語» o «한국어» en el menú de idiomas: el traductor de mentira los devuelve igual y REX hace bien en dejar el original.
      const idiomas = new Set(t.servidor.lineas.slice(desde).filter(x => /^[\p{Script=Han}\p{Script=Hiragana}\p{Script=Katakana}\p{Script=Hangul}]+$/u.test(x))).size;
      exige(f.total > 0 && f.fallidas === idiomas && f.hechas + f.fallidas === f.total, `Terminó con ${f.hechas} de ${f.total} textos (${f.fallidas} fallaron). ${f.mensaje}`);
      for (let i = 0; ; i++) try { await rex.orden('traduccion_aplicar', { carpeta: dir, origen: 'en', destino: 'es' }); break; } catch (e) { if (i > 10 || !/Espera a que termine/.test(e.message)) throw e; await S(300); }
      if (J.unity) { // lo mismo que pide el juego mientras se juega
        const ini = fs.readFileSync(path.join(dir, 'BepInEx/config/AutoTranslatorConfig.ini'), 'utf8'), url = ini.match(/^Url=(.+)$/m)[1].trim();
        const r = await fetch(url + '?from=en&to=es&text=' + encodeURIComponent('Welcome to the forest, traveler.'));
        exige(!/muestra/.test(nota) || await r.text() === falso.traducir('Welcome to the forest, traveler.'), 'REX no contestó al traductor en vivo.');
      }
      return `Tradujo ${f.total} textos.${nota}`;
    });

    // ---- partida ----
    let guardado, antes, cheat = false;
    if (J.partida) cheat = await paso('partida', async () => {
      if (J.abre && !abrio && mirar === jugar) return { no: 'Hace falta abrir el juego para tener una partida.' };
      const l = await rex.orden('cheats_listar', { carpeta: dir });
      const g = l.guardados.find(x => J.partida.test(x.archivo.split(/[/:]/).pop()));
      exige(g, 'No vio la partida guardada.');
      guardado = g.archivo; orig.ruta = path.join(l.carpeta.split(' · ')[0], path.basename(g.archivo));
      if (!fs.existsSync(orig.ruta)) orig.ruta = path.join(dir, archivos(dir).find(f => J.partida.test(path.basename(f)) && !/rex_copias/.test(f)));
      antes = fs.readFileSync(orig.ruta);
      if (l.tipo === 'rpgmaker') {
        const e = await rex.orden('cheats_leer', { carpeta: dir, archivo: guardado });
        exige(e.oro === 350, `Leyó ${e.oro} de dinero y eran 350.`);
        await rex.orden('cheats_guardar', { carpeta: dir, archivo: guardado, cambios: { oro: ORO } });
        exige((await rex.orden('cheats_leer', { carpeta: dir, archivo: guardado })).oro === ORO, 'El cambio no quedó guardado.');
      } else {
        const f = await rex.orden('cheats_ficha', { carpeta: dir, archivo: guardado });
        const c = f.secciones.flatMap(s => s.campos).find(c => c.valor === 350);
        exige(c, 'Abrió la partida, pero no encontró el dinero.');
        await rex.orden('cheats_ficha_guardar', { carpeta: dir, archivo: guardado, cambios: { [c.clave]: ORO } });
      }
      exige(!fs.readFileSync(orig.ruta).equals(antes), 'La partida quedó igual que antes.');
      return `Cambió el dinero de 350 a ${ORO}.`;
    });
    let menu = false;
    if (J.menu) menu = await paso('menu', async () => { await rex.orden('modmenu_instalar', { carpeta: dir }); exige((await rex.orden('modmenu_estado', { carpeta: dir })).instalado, 'No quedó puesto.'); return 'Puesto en el juego.'; });

    // ---- mirar dentro del juego ----
    if ((abrio || mirar !== jugar) && tradujo) await paso('dentro', async () => {
      if (cheat && !J.unity) { // con la partida nueva ya no se repite la historia: primero se mira el texto con otra
        const v = await mirar('con_partida');
        exige(de(v, 'estado')[0]?.oro === ORO, `En el juego el dinero salió ${de(v, 'estado')[0]?.oro} y debía ser ${ORO}.`);
        fs.renameSync(orig.ruta, orig.ruta + '.aparte');
      }
      let v; try { v = await mirar('traducido', J.unity ? 100 : undefined); } finally { if (fs.existsSync(orig.ruta + '.aparte')) { fs.rmSync(orig.ruta, { force: true }); fs.renameSync(orig.ruta + '.aparte', orig.ruta); } }
      if (J.unity) return { no: 'El juego abre y sigue andando con la traducción puesta, pero no se pudo comprobar que el texto traducido salga en pantalla.' };
      const d = de(v, 'dialogo'), sin = d.filter(x => !plano(x).includes(falso.MARCA.trim()));
      exige(d.length && !sin.length, `Salieron sin traducir ${sin.length} de ${d.length} diálogos: «${plano(sin[0])}».`);
      const roto = d.findIndex((x, i) => plano(x) !== plano(falso.traducir(orig.dialogos[i])));
      exige(roto < 0, `Un diálogo salió distinto: «${plano(d[roto])}» y debía ser «${plano(falso.traducir(orig.dialogos[roto]))}».`);
      const o = de(v, 'opciones').flat().filter(x => !x.startsWith(falso.MARCA));
      exige(!o.length, `Una opción salió sin traducir: «${o[0]}».`);
      if (menu) exige(de(v, 'menu')[0] === true, 'El menú de trucos no abrió dentro del juego.');
      return `${mirar === sinVentana ? 'Revisado sin ventana (con Ruby, no con el juego de verdad): ' : ''}Los ${d.length} diálogos y las opciones salen traducidos, con tildes y ñ${cheat ? '; el dinero cambiado aparece en la partida' : ''}${menu ? '; el menú de trucos abre' : ''}.`;
    });

    // ---- deshacer ----
    await paso('deshacer', async () => {
      const fallos = [];
      const intenta = async (que, f) => { try { await f(); } catch (e) { fallos.push(que + ': ' + e.message); } };
      if (menu) await intenta('menú', () => rex.orden('modmenu_quitar', { carpeta: dir }));
      if (cheat) await intenta('partida', async () => { await rex.orden('cheats_deshacer', { carpeta: dir, archivo: guardado }); exige(fs.readFileSync(orig.ruta).equals(antes), 'no volvió a ser la de antes'); });
      if (tradujo || J.unity || J.id === 'renpy') await intenta('traducción', () => rex.orden('traduccion_deshacer', { carpeta: dir }));
      const dif = diferencias(original, foto(dir));
      const copias = dif.filter(d => /^sobra (.*(_original_REX|REX_original)\/|game\/rex_textos\.json$)/.test(d)), serio = dif.filter(d => !copias.includes(d));
      R.diferencias = serio;
      exige(!fallos.length && !serio.length, [...fallos, serio.length ? `Quedaron ${serio.length} archivos distintos: ${serio.slice(0, 4).join(', ')}` : ''].filter(Boolean).join('. '));
      return 'El juego quedó exactamente como estaba' + (copias.length ? ' (REX conserva su copia para poder volver a traducir).' : '.');
    });
    await rex.orden('biblioteca_quitar', { id: ficha.id }).catch(() => {});
  }
  // Fondo del escritorio: botón → REX → rex-fondo. GitHub no tiene gráfica, así que allí lo correcto es que lo explique.
  const fondo = !WIN ? '' : await rex.js(`const o = { fondo: 'montana', como: 'vivo', calidad: 'media', tiempo: 'h1', raton: true, bateria: false };
    try { await __TAURI__.core.invoke('fondo_escritorio_poner', await RexFondoEscritorio.armar(o)); }
    catch (e) { return /OpenGL/.test(e) ? '' : 'no se pudo poner: ' + e; }
    const e = await __TAURI__.core.invoke('fondo_escritorio_estado'); await __TAURI__.core.invoke('fondo_escritorio_quitar');
    return !e ? 'se puso, pero no contesta' : await __TAURI__.core.invoke('fondo_escritorio_estado') ? 'no se quitó' : '';`).catch(e => e.message);
  console.log('Fondo del escritorio:', fondo || 'bien');
  const enPantalla = !WIN ? '' : await require('./pantalla.js')(rex, t, n => pantalla(path.join(SALIDA, n + '.png'))).catch(e => e.message);
  console.log('Traducir la pantalla:', enPantalla || 'bien');
  const voces = !WIN ? '' : await require('./voces.js')(rex, t, n => pantalla(path.join(SALIDA, n + '.png'))).catch(e => e.message);
  console.log('Subtítulos de voces:', voces || 'bien');
  await rex.foto(path.join(SALIDA, 'rex.png')).catch(() => {});
  const errores = await rex.js('return window.__err').catch(() => []);
  if (fondo) errores.push('Fondo del escritorio: ' + fondo);
  if (enPantalla) errores.push('Traducir la pantalla: ' + enPantalla);
  if (voces) errores.push('Subtítulos de voces: ' + voces);
  const vivo = rex.vivo();
  await rex.cerrar(); t.servidor.close();
  const D = { version, sistema: WIN ? 'Windows' : 'Linux', fecha: new Date().toISOString(), minutos: Math.round((Date.now() - inicio) / 60000), vivo, errores, resultados };
  fs.writeFileSync(path.join(SALIDA, 'informe.json'), JSON.stringify(D, null, 1));
  const md = informe(D); fs.writeFileSync(path.join(SALIDA, 'informe.md'), md);
  console.log('\n' + md);
  if (process.env.GITHUB_STEP_SUMMARY) fs.appendFileSync(process.env.GITHUB_STEP_SUMMARY, md);
  process.exit(!vivo || fondo || enPantalla || resultados.some(r => r.pasos.some(p => p.estado === 'mal')) ? 1 : 0);
})().catch(e => { console.error('✗ La prueba no pudo seguir:', e.message); process.exit(1); });
