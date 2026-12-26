// Habla con la ventana de REX ya compilado: llama a sus comandos igual que lo hacen los botones.
// Windows: WebView2 con puerto de depuración. Linux: tauri-driver + WebKitWebDriver. CAZU
const { spawn, execFileSync } = require('child_process'), fs = require('fs');
const S = ms => new Promise(r => setTimeout(r, ms));
const WIN = process.platform === 'win32';

async function abrirWindows(exe, registro) {
  const puerto = 9333;
  const p = spawn(exe, [], { env: { ...process.env, WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: `--remote-debugging-port=${puerto} --remote-allow-origins=*` }, stdio: ['ignore', registro, registro] });
  let url, vio = '';
  for (let i = 0; i < 120 && !url; i++) {
    await S(500);
    if (p.exitCode !== null) throw Error('REX se cerró al abrir (código ' + p.exitCode + ')');
    try { const l = await (await fetch(`http://127.0.0.1:${puerto}/json`)).json(); vio = JSON.stringify(l.map(t => [t.type, t.url])); url = l.find(t => t.type === 'page' && /tauri|index/.test(t.url))?.webSocketDebuggerUrl; } catch (e) { vio = String(e.cause?.code || e.message); }
  }
  if (!url) {
    // Pistas para el registro de GitHub: ¿arrancó WebView2?, ¿con qué opciones?
    try { console.log(execFileSync('powershell', ['-NoProfile', '-Command', `Get-CimInstance Win32_Process -Filter "Name='msedgewebview2.exe' OR Name='rex.exe'" | ForEach-Object { $_.CommandLine.Substring(0, [Math]::Min(700, $_.CommandLine.Length)) }; Get-Content "$env:LOCALAPPDATA\\com.*rex*\\logs\\rex.log" -Tail 20`], { encoding: 'utf8' })); } catch { /* sin pistas */ }
    throw Error('La ventana de REX no abrió en 60 segundos (' + vio + ')');
  }
  // Con la página suspendida, WebView2 corta a ratos esta conexión, aunque la página sigue ahí: se conecta otra vez a la misma.
  let ws, n = 0, conectando = null; const espera = new Map();
  const conectar = () => conectando ??= new Promise((ok, mal) => {
    const w = new WebSocket(url);
    w.onopen = () => { ws = w; ok(); };
    w.onerror = () => mal(Error('no pude hablar con la ventana de REX'));
    w.onmessage = m => { const d = JSON.parse(m.data); const e = espera.get(d.id); if (e) { espera.delete(d.id); d.error ? e[1](Error(d.error.message)) : e[0](d.result); } };
    w.onclose = () => { if (ws === w) ws = null; for (const e of espera.values()) e[1](Error('se cortó la conexión con la ventana de REX')); espera.clear(); };
  }).finally(() => { conectando = null; });
  await conectar();
  const cdp = async (method, params = {}) => {
    if (!ws) { await conectar(); console.log('  (conectado otra vez a la misma ventana)'); }
    return new Promise((ok, mal) => { espera.set(++n, [ok, mal]); ws.send(JSON.stringify({ id: n, method, params })); });
  };
  return {
    async correr(codigo, args) {
      const r = await cdp('Runtime.evaluate', { expression: `(async a=>{${codigo}})(${JSON.stringify(args)}).then(v=>({v}),e=>({e:String(e&&e.message||e)}))`, awaitPromise: true, returnByValue: true });
      return r.result.value;
    },
    foto: async f => fs.writeFileSync(f, Buffer.from((await cdp('Page.captureScreenshot')).data, 'base64')),
    cerrar: async () => { p.kill(); await S(1000); },
    vivo: () => p.exitCode === null,
  };
}

async function abrirLinux(exe, registro) {
  const p = spawn('dbus-run-session', ['--', 'tauri-driver', '--port', '4444'], { env: { ...process.env, WEBKIT_DISABLE_COMPOSITING_MODE: '1' }, stdio: ['ignore', registro, registro], detached: true });
  await S(1500);
  const pide = async (method, ruta, b) => { const r = await (await fetch('http://127.0.0.1:4444' + ruta, { method, headers: { 'content-type': 'application/json' }, body: b && JSON.stringify(b) })).json(); if (r.value?.error) throw Error(r.value.message); return r.value; };
  const s = '/session/' + (await pide('POST', '/session', { capabilities: { alwaysMatch: { 'tauri:options': { application: exe } } } })).sessionId;
  await pide('POST', s + '/timeouts', { script: 600000 });
  return {
    correr: (codigo, args) => pide('POST', s + '/execute/async', { script: `const fin=arguments[arguments.length-1];(async a=>{${codigo}})(arguments[0]).then(v=>fin({v}),e=>fin({e:String(e&&e.message||e)}))`, args: [args] }),
    foto: async f => fs.writeFileSync(f, Buffer.from(await pide('GET', s + '/screenshot'), 'base64')),
    cerrar: async () => { try { process.kill(-p.pid, 'SIGTERM'); } catch { /* ya */ } await S(1000); },
    vivo: () => p.exitCode === null,
  };
}

/** Abre REX. js(código, ...args) corre en su ventana; orden(comando, datos) = lo que hace un botón. */
module.exports = async function abrirRex(exe, archivoRegistro) {
  const v = await (WIN ? abrirWindows : abrirLinux)(exe, fs.openSync(archivoRegistro, 'w'));
  const js = async (codigo, ...args) => { const r = await v.correr(codigo, args); if (r?.e) throw Error(r.e); return r?.v; };
  for (let i = 0; ; i++) { if (await js('return !!(window.__TAURI__&&window.__TAURI__.core)').catch(() => false)) break; if (i > 60) throw Error('REX abrió pero su página no cargó'); await S(500); }
  return { ...v, js, orden: (c, d = {}) => js('return await window.__TAURI__.core.invoke(a[0],a[1])', c, d) };
};
