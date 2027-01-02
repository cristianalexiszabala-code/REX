// Buscar escribiendo lo que quieres. Uso: node pruebas/buscar/probar.js [carpeta-para-capturas]
const { chromium } = require('playwright');
const path = require('path'), assert = require('assert');
const URL_ = 'file://' + path.resolve(__dirname, '../../ui/index.html');
const capturas = process.argv[2];

// frase → destino que debe salir primero
const FRASES = {
  es: { 'más dinero': 'dinero', 'quiero mas plata': 'dinero', 'dinreo': 'dinero', 'hacerme rico': 'dinero', 'diner': 'dinero', 'conseguir objetos': 'objetos', 'subir nivel': 'nivel', 'vida infinita': 'vida', 'god mode': 'vida',
    'va lento': 'juego-lento', 'el juego se traba': 'juego-lento', 'tiene tirones': 'juego-lento', 'quiero verlo en español': 'traducir', 'trduccion': 'traducir', 'traduc': 'traducir', 'quitar parche': 'quitar-trad', 'traducir sin api': 'sin-ia', 'traducir la pantalla': 'pantalla', 'ocr': 'pantalla', 'subtitulos para las voces': 'voces', 'doblaje': 'voces', 'doblar': 'voces', 'voz en español': 'voces', 'lo que dicen': 'voces', 'corregir traduccion': 'corregir', 'frase mal traducida': 'corregir', 'f8': 'corregir',
    'se calienta mucho': 'temperatura', 'vaciar ram': 'ram', 'cerrar chrome': 'cerrar-apps', 'no arranca': 'no-abre', 'disco lleno': 'espacio', 'conectar el celu': 'celular', 'instalar mods': 'mods', 'letra pequeña': 'letra',
    'silenciar': 'sonido', 'cambiar los colores': 'colores', 'wallpaper': 'fondo', 'estoy aburrido': 'que-jugar', 'cambiar la carátula': 'portada', 'se borró la partida': 'recuperar', 'importar de steam': 'tiendas',
    'necesito plata para comprar armas': 'dinero', 'como hago para que el juego vaya mas rapido': 'juego-lento', 'no quiero notificaciones': 'avisos', 'esconder mascota': 'mascota', 'el juego no sirve': 'no-abre', 'desinstalar juego': 'quitar-juego',
    'clave de gemini': 'clave-ia', 'donde estan mis partidas': 'mis-partidas', 'recuperar mi partida': 'recuperar', 'gastar menos bateria': 'aj:rend.adaptable', 'ver fps': 'fps', 'teclas': 'atajos' },
  en: { 'more money': 'dinero', 'translate screen': 'pantalla', 'voice subtitles': 'voces', 'fix translation': 'corregir', 'game is slow': 'juego-lento', 'translate game': 'traducir', 'connect phone': 'celular', 'free disk space': 'espacio' },
  pt: { 'mais dinheiro': 'dinero', 'jogo travando': 'juego-lento', 'traduzir jogo': 'traducir', 'conectar celular': 'celular', 'letra maior': 'letra' },
  fr: { "plus d'argent": 'dinero', 'le jeu rame': 'juego-lento', 'traduire le jeu': 'traducir', 'connecter le téléphone': 'celular', 'couper le son': 'sonido' },
  de: { 'mehr geld': 'dinero', 'spiel ruckelt': 'juego-lento', 'spiel übersetzen': 'traducir', 'handy verbinden': 'celular', 'festplatte voll': 'espacio' },
  it: { 'più soldi': 'dinero', 'gioco scatta': 'juego-lento', 'tradurre il gioco': 'traducir', 'collegare telefono': 'celular', 'schermo nero': 'no-abre' },
  ja: { '画面翻訳': 'pantalla', '吹き替え': 'voces', '誤訳': 'corregir', 'お金を増やしたい': 'dinero', 'ゲームが重い': 'juego-lento', 'ゲーム翻訳': 'traducir', 'スマホ接続': 'celular', '文字を大きく': 'letra' },
  ko: { '돈 늘리기': 'dinero', '게임이 느려': 'juego-lento', '게임 번역': 'traducir', '휴대폰 연결': 'celular', '소리 끄기': 'sonido' },
  zh: { '我想要更多金钱': 'dinero', '游戏很卡': 'juego-lento', '翻译游戏': 'traducir', '连接手机': 'celular', '打不开': 'no-abre' },
};
const NADA = ['xqzvw', 'jjjjkkk', 'qwpoeiru', 'zzz plmk', 'ffff'];
const JUEGOS = [['a', 'Stardew Valley', 'MonoGame', 300], ['b', 'Planet Lust', 'Unity', 200], ['c', 'Evenicle', 'AliceSoft', 100]]
  .map(([id, nombre, motor, v]) => ({ id, nombre, motor, carpeta: 'C:\\j\\' + id, exe: 'C:\\j\\' + id + '\\g.exe', ultima_vez: v, minutos_jugados: 10, favorito: false, portada: '', tecnologias: [], acelerador: 'normal', ficha: null }));

// Pasa el comienzo de 3 pasos (nombre, juegos, qué hacer).
async function entrar(p) {
  const apodo = p.locator('.rxp-capa input[placeholder*=apodo], .rxp-capa #rx3p-nom');
  if (await apodo.count()) await apodo.first().fill('Prueba');
  for (let i = 0; i < 6 && await p.locator('.rxp-capa .rxp-btn').count(); i++) {
    // Con clics del DOM: las tarjetas se mueven al entrar y Playwright las ve «inestables».
    await p.evaluate(() => { const c = document.querySelector('.rxp-capa'); c?.querySelector('[data-meta][aria-pressed="false"]') && !c.querySelector('[data-meta][aria-pressed="true"]') && c.querySelector('[data-meta]').click(); });
    await p.evaluate(() => { const c = document.querySelector('.rxp-capa'); (c?.querySelector('.rx3p-pie .rxp-btn') || c?.querySelector('.rxp-btn'))?.click(); });
    await p.waitForTimeout(500);
  }
}

async function abrir(nav, errores, { juegos = JUEGOS, partidas = 1, tipo = 'rpgmaker', tema = 'neon', llamadas = [] } = {}) {
  const ctx = await nav.newContext({ viewport: { width: 1280, height: 800 }, userAgent: 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) Edg/140' });
  await ctx.addInitScript(({ juegos, partidas, tipo, tema }) => {
    localStorage.setItem('rex-idioma-elegido', '1'); localStorage.setItem('rex.linux.avisoVisto', '1');
    localStorage.setItem('rex.tutorial', '{"pc":1,"cel":1,"que":1}'); sessionStorage.setItem('rex-saludo', '1');
    localStorage.setItem('rex-pref', JSON.stringify({ tema }));
    window.__llamadas = [];
    const lista = Array.from({ length: partidas }, (_, i) => ({ archivo: 'file' + (i + 1), titulo: 'Partida ' + (i + 1), fecha: 1700000000, tam: 2048, copias: false }));
    const R = {
      biblioteca_listar: () => juegos,
      pantalla_estado: () => ({ disponible: true, encendido: false, lectores: ['en', 'es'] }),
      voces_estado: () => ({ disponible: true, encendido: false, viendo: false, modelos: { ja: false, en: true }, descargando: null }),
      cheats_listar: () => ({ tipo, motor: tipo === 'ficha' ? 'Unity · perfil' : 'RPG Maker MV', familia: tipo === 'ficha' ? 'unity' : 'rpgmv', guardados: lista }),
      cheats_leer: () => ({ oro: 100, objetos: [{ id: 1, tipo: 'objeto', nombre: 'Poción', cantidad: 1 }], personajes: [{ indice: 1, nombre: 'Ana', nivel: 3, habilidades: [] }], habilidades_bd: [], variables: [], interruptores: [], relaciones: [], amor: [] }),
      cheats_ficha: () => ({ perfil: 'Unity · prueba', secciones: [{ titulo: 'Otros', explica: '', campos: [{ nombre: 'Día', clave: 'd', valor: 1, min: 0, max: 9, entero: true }] }, { titulo: 'Cartera', explica: '', campos: [{ nombre: 'Dinero', clave: 'm', valor: 5, min: 0, max: 999, entero: true }] }] }),
    };
    window.__TAURI__ = { core: { invoke: async c => { window.__llamadas.push(c); if (R[c]) return R[c](); throw 'sin simular'; } }, event: { listen: async () => () => {} } };
  }, { juegos, partidas, tipo, tema });
  const p = await ctx.newPage();
  p.on('pageerror', e => errores.push(String(e)));
  p.on('console', m => m.type() === 'error' && !/ERR_FILE_NOT_FOUND|Failed to load resource|sin simular/.test(m.text()) && errores.push(m.text()));
  await p.goto(URL_); await p.waitForTimeout(900);
  await entrar(p);
  await p.keyboard.press('Escape');
  // El comienzo lleva a la meta elegida un poco después: se espera antes de empezar.
  await p.waitForTimeout(1500);
  await p.evaluate(() => { window.RexRecorrido?.cerrar?.(); ir('inicio'); });
  return p;
}
const escribir = async (p, t) => { await p.evaluate(() => { window.cerrarPaletaPrueba = 0; abrirPaleta(); }); await p.fill('#paletaTxt', t); };
const buscarY = async (p, t) => { await p.evaluate(() => document.querySelectorAll('.rxq-dest').forEach(e => e.classList.remove('rxq-dest'))); await escribir(p, t); await p.keyboard.press('Enter'); };
const senalado = async (p, sel, ms = 6000) => { await p.waitForSelector('.rxq-dest', { timeout: ms }); if (sel) assert(await p.evaluate(s => !!document.querySelector('.rxq-dest')?.matches(s), sel), 'señaló otra cosa, no ' + sel + ': ' + await p.evaluate(() => { const e = document.querySelector('.rxq-dest'); return e && e.tagName + '#' + e.id + '.' + e.className; })); };
const foto = async (p, n) => { if (capturas) { await p.waitForTimeout(350); await p.screenshot({ path: path.join(capturas, n + '.png') }); } };

(async () => {
  const nav = await chromium.launch(), errores = [];
  let p = await abrir(nav, errores);
  await p.waitForFunction(() => window.RexAjustesIdiomas && Object.keys(RexAjustesIdiomas).length >= 8, null, { timeout: 8000 });

  // 1: motor
  const fallos = await p.evaluate(([FRASES, NADA]) => {
    const f = [];
    for (const [l, casos] of Object.entries(FRASES)) {
      RexIdioma.actual = l;
      for (const [t, id] of Object.entries(casos)) { const r = RexBuscar.buscar(t); if (r[0]?.id !== id) f.push(`${l} «${t}» → ${r.slice(0, 3).map(x => x.id)} (esperaba ${id})`); }
    }
    RexIdioma.actual = 'es';
    for (const t of NADA) { const r = RexBuscar.buscar(t); if (r.length) f.push(`«${t}» no debía dar nada: ${r.map(x => x.id)}`); }
    return f;
  }, [FRASES, NADA]);
  assert.deepStrictEqual(fallos, [], fallos.join('\n'));
  console.log('motor: ' + Object.values(FRASES).reduce((n, c) => n + Object.keys(c).length, 0) + ' frases y ' + NADA.length + ' sin sentido');
  const nombres = await p.evaluate(() => ({ solo: RexBuscar.buscar('stardew')[0], frase: RexBuscar.buscar('dinero en planet lust')[0], generico: RexBuscar.buscar('más dinero').filter(r => r.id === 'dinero').length }));
  assert.strictEqual(nombres.solo.id, 'juego:a'); assert.strictEqual(nombres.frase.id, 'dinero'); assert.strictEqual(nombres.frase.juego, 'Planet Lust'); assert.strictEqual(nombres.generico, 3);
  // un nombre de tres letras también cuenta, y el de un juego no se confunde con erratas de otra cosa
  assert.deepStrictEqual(await p.evaluate(() => { const a = JUEGOS; JUEGOS = [...a, { id: 'g', nombre: 'GTA V', carpeta: 'g' }]; const r = [RexBuscar.buscar('gta dinero')[0].juego, RexBuscar.buscar('stardew').length]; JUEGOS = a; return r; }), ['GTA V', 1]);

  // 2: en la página
  await escribir(p, ''); await foto(p, '1-caja-vacia-neon');
  await p.click('#paletaLista li >> text=Más dinero'); assert.strictEqual(await p.inputValue('#paletaTxt'), 'Más dinero');
  await foto(p, '2-mas-dinero-neon');
  await p.keyboard.press('Enter'); await senalado(p, '#chOro'); // una partida
  assert.strictEqual(await p.evaluate(() => abierto), 'a');
  await buscarY(p, 'dinero en planet lust'); await senalado(p, '#chOro'); assert.strictEqual(await p.evaluate(() => [abierto, chCarpeta.slice(-1)].join()), 'b,b');
  await p.evaluate(() => ir('inicio'));
  await buscarY(p, 'letra pequeña'); await senalado(p, '[data-fila="ui.texto"]'); await foto(p, '3-ajuste-senalado-neon'); // fuera de Ajustes
  await buscarY(p, 'silenciar'); await senalado(p, '[data-fila="son.activos"]'); // ya dentro

  // 3: todos los destinos acaban con algo señalado o una ventana abierta
  const ids = await p.evaluate(() => RexBuscar.destinos().filter(d => !d.si || d.si()).map(d => [d.id, d.t]));
  const DIALOGOS = { error: 1, actualizar: 1, tutorial: 1 };
  for (const [id, t] of ids) {
    await p.evaluate(() => { document.querySelectorAll('.rxq-dest').forEach(e => e.classList.remove('rxq-dest')); ir('inicio'); });
    await p.waitForTimeout(400); // el cambio de pantalla tiene transición
    await escribir(p, t);
    const i = await p.evaluate(id => filtrados.findIndex(r => r.id === id), id);
    assert(i >= 0, 'no sale por su título: ' + id);
    await p.evaluate(i => ejecutar(i), i);
    if (DIALOGOS[id]) { await p.waitForTimeout(400); const capas = await p.evaluate(() => [...document.body.children].filter(e => /^(DIV|DIALOG|SECTION)$/.test(e.tagName) && getComputedStyle(e).position === 'fixed' && e.offsetWidth > 300 && e.id !== 'paleta').length); assert(capas > 0, 'no abrió: ' + id); await p.reload(); await p.waitForTimeout(1500); await p.keyboard.press('Escape'); continue; }
    try { await senalado(p); } catch (e) { throw new Error('sin señal: ' + id + ' ' + await p.evaluate(() => JSON.stringify({ pag: document.querySelector('.pagina.visible')?.id, f: filtrados.slice(0,3).map(r => r.id + r.juego), tc: trCarpeta, corr: trCorriendo, g: document.querySelector('#trGuia').getClientRects().length })) + errores); }
  }
  console.log('destinos: ' + ids.length);
  const cambian = await p.evaluate(() => __llamadas.filter(c => /ram_liberar|apps_cerrar|_instalar|_guardar|_aplicar|_deshacer|_quitar|traducir_iniciar|traduccion_iniciar|optimiz.*aplicar|potencia_poner|_borrar|_mover/.test(c)));
  assert.deepStrictEqual(cambian, [], 'el buscador ejecutó algo');

  // 4: tiempo por tecla con 300 juegos
  const ms = await p.evaluate(() => {
    const antes = JUEGOS; JUEGOS = Array.from({ length: 300 }, (_, i) => ({ id: 'x' + i, nombre: 'Juego número ' + i + ' de prueba larga', ultima_vez: i }));
    RexBuscar.buscar('a'); const t = [];
    for (const f of ['quiero mas dinero', 'el juego va lento', 'trduccion al español']) for (let i = 1; i <= f.length; i++) { const a = performance.now(); RexBuscar.buscar(f.slice(0, i)); t.push(performance.now() - a); }
    JUEGOS = antes; t.sort((a, b) => a - b); return [t[t.length >> 1], t[t.length - 1]];
  });
  console.log(`por tecla: mediana ${ms[0].toFixed(1)} ms, peor ${ms[1].toFixed(1)} ms`);
  assert(ms[0] < 8, 'lento');
  await p.context().close();

  // varias partidas: señala la lista y, al elegir, pasa a lo que buscaba
  p = await abrir(nav, errores, { partidas: 3 });
  await buscarY(p, 'subir nivel'); await senalado(p, '#chPartidas');
  await p.click('#chPartidas .partida >> nth=1'); await p.waitForSelector('.ch-tab[data-t="grupo"].rxq-dest', { timeout: 6000 });
  await p.context().close();

  // otro motor (ficha): abre la sección que tiene el dinero
  p = await abrir(nav, errores, { tipo: 'ficha' });
  await buscarY(p, 'más dinero'); await p.waitForSelector('#fiCampos .ch-fila.rxq-dest', { timeout: 8000 });
  assert.strictEqual(await p.inputValue('#fiBusca'), 'Dinero');
  await p.context().close();

  // biblioteca vacía
  p = await abrir(nav, errores, { juegos: [] });
  await escribir(p, 'más dinero');
  assert.strictEqual(await p.evaluate(() => filtrados[0].d), 'Primero agrega un juego');
  await p.keyboard.press('Enter'); await senalado(p, '#bibMas');
  await escribir(p, 'xqzvw'); assert(await p.locator('#paletaNada').isVisible()); assert.strictEqual(await p.locator('#paletaLista li').count(), 1);
  await p.context().close();

  for (const tema of capturas ? ['pop', 'suave'] : []) {
    p = await abrir(nav, errores, { tema });
    await escribir(p, ''); await foto(p, '1-caja-vacia-' + tema);
    await p.fill('#paletaTxt', 'más dinero'); await foto(p, '2-mas-dinero-' + tema);
    await buscarY(p, 'letra pequeña'); await senalado(p); await foto(p, '3-ajuste-senalado-' + tema);
    await p.context().close();
  }
  assert.deepStrictEqual(errores, []);
  await nav.close(); console.log('OK');
})().catch(e => { console.error(e.message || e); process.exit(1); });
