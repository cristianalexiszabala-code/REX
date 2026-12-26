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
  const ws = new WebSocket(url), espera = new Map(); let n = 0;
  await new Promise((ok, mal) => { ws.onopen = ok; ws.onerror = () => mal(Error('no pude hablar con la ventana de REX')); });
  ws.onmessage = m => { const d = JSON.parse(m.data); const e = espera.get(d.id); if (e) { espera.delete(d.id); d.error ? e[1](Error(d.error.message)) : e[0](d.result); } };
  let cerrando = false;
  ws.onclose = () => {
    if (!cerrando) pistas(p, puerto);
    for (const e of espera.values()) e[1](Error('la ventana de REX se cerró')); espera.clear();
  };
  const cdp = (method, params = {}) => new Promise((ok, mal) => { if (ws.readyState !== 1) return mal(Error('la ventana de REX se cerró')); espera.set(++n, [ok, mal]); ws.send(JSON.stringify({ id: n, method, params })); });
  return {
    async correr(codigo, args) {
      const r = await cdp('Runtime.evaluate', { expression: `(async a=>{${codigo}})(${JSON.stringify(args)}).then(v=>({v}),e=>({e:String(e&&e.message||e)}))`, awaitPromise: true, returnByValue: true });
      return r.result.value;
    },
    foto: async f => fs.writeFileSync(f, Buffer.from((await cdp('Page.captureScreenshot')).data, 'base64')),
    cerrar: async () => { cerrando = true; p.kill(); await S(1000); },
    vivo: () => p.exitCode === null,
  };
}

/** La ventana se fue a mitad de la prueba: qué quedó vivo, cuánta memoria había y qué anotaron REX y Windows. */
function pistas(p, puerto) {
  console.log(`  LA VENTANA SE FUE ${new Date().toISOString()} · REX ${p.exitCode === null ? 'sigue vivo' : 'cerrado con código ' + p.exitCode} · memoria libre ${Math.round(require('os').freemem() / 1048576)} MB`);
  const o = `$ErrorActionPreference='SilentlyContinue'
    Get-CimInstance Win32_OperatingSystem | ForEach-Object { "memoria con disco, libre: $([int]($_.FreeVirtualMemory/1024)) de $([int]($_.TotalVirtualMemorySize/1024)) MB" }
    Get-Process | Where-Object { $_.Name -match 'rex|msedgewebview2|Unity' } | ForEach-Object { "$($_.Name) $($_.Id) $([int]($_.PrivateMemorySize64/1MB)) MB, abierto $($_.StartTime.ToUniversalTime().ToString('HH:mm:ss'))" }
    Get-WinEvent -FilterHashtable @{LogName='Application','System';StartTime=(Get-Date).AddMinutes(-6);Level=1,2,3} -MaxEvents 12 | ForEach-Object { "$($_.TimeCreated.ToUniversalTime().ToString('HH:mm:ss')) $($_.ProviderName): $(($_.Message -replace '\s+',' ').Substring(0,[Math]::Min(400,$_.Message.Length)))" }
    Get-Content "$env:LOCALAPPDATA\com.cazu.rex\logs\rex.log" -Encoding utf8 -Tail 30`;
  try { console.log(execFileSync('powershell', ['-NoProfile', '-Command', o], { encoding: 'utf8', timeout: 180000 })); } catch (e) { console.log('  sin pistas: ' + String(e.message).slice(0, 200)); }
  fetch(`http://127.0.0.1:${puerto}/json`).then(r => r.json()).then(l => console.log('  ventanas: ' + JSON.stringify(l.map(t => [t.type, t.url]))), e => console.log('  el navegador no contesta: ' + (e.cause?.code || e.message)));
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
