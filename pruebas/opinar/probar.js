// Página «Cuéntanos qué tal», con el servidor, giscus y Turnstile falsos.
// Uso: node pruebas/opinar/probar.js [carpeta-para-capturas]
const { chromium } = require('playwright');
const fs = require('fs'), path = require('path'), assert = require('assert');
const DOCS = path.resolve(__dirname, '../../docs');
const WEB = 'https://cristianalexiszabala-code.github.io/REX/';
const API = 'https://opiniones.prueba', MARCA = 'https://API-DE-OPINIONES.invalid';
const HILO = 'https://github.com/cristianalexiszabala-code/REX/discussions/12#discussioncomment-1';
const capturas = process.argv[2];
const TIPOS_MIME = { '.html': 'text/html; charset=utf-8', '.js': 'text/javascript; charset=utf-8', '.svg': 'image/svg+xml' };
const GISCUS = `(()=>{const s=document.currentScript,f=document.createElement('iframe');f.className='giscus-frame';f.title='Comentarios';
  f.src='https://giscus.app/widget?'+new URLSearchParams(s.dataset);const c=document.querySelector('.giscus');c.textContent='';c.append(f);
  const u=new URL(location.href);if(u.searchParams.get('giscus')){localStorage.setItem('giscus-session',u.searchParams.get('giscus'));u.searchParams.delete('giscus');history.replaceState(null,'',u)}})();`;
const MARCO = `<body style="margin:0;color:#ccc;font:15px sans-serif"><p style="border:1px dashed #666;border-radius:8px;padding:30px;text-align:center">Aquí van los comentarios de GitHub (giscus)</p>
  <script>parent.postMessage({giscus:{resizeHeight:120}},'*')</script>`;
const TURNSTILE = `window.turnstile={render(d,o){const c=document.querySelector(d);const b=document.createElement('button');b.type='button';b.id='resolver';b.textContent='Soy una persona';
  b.onclick=()=>o.callback('ficha-buena');c.append(b);window.__captcha=o;return 1},reset(){window.__resets=(window.__resets||0)+1},remove(){document.querySelector('#captcha').textContent=''}};`;

async function pagina(navegador, op = {}) {
  const ctx = await navegador.newContext({ locale: 'es-CO', viewport: op.ventana || { width: 1100, height: 900 }, deviceScaleFactor: capturas ? 2 : 1, permissions: ['clipboard-read', 'clipboard-write'] });
  const p = await ctx.newPage();
  const e = { ctx, p, mandado: [], errores: [], responde: op.responde || (() => ({ status: 200, body: { enlace: HILO } })) };
  p.on('pageerror', x => e.errores.push(String(x)));
  p.on('console', m => /Content Security Policy/.test(m.text()) && e.errores.push(m.text()));
  p.on('dialog', d => { e.errores.push('diálogo: ' + d.message()); d.dismiss(); });
  await ctx.route('**/*', async r => {
    const u = new URL(r.request().url());
    if (r.request().url().startsWith(WEB)) {
      const f = path.join(DOCS, u.pathname.replace('/REX/', ''));
      if (!fs.existsSync(f)) return r.fulfill({ status: 404, body: '' });
      let body = fs.readFileSync(f);
      if (f.endsWith('opinar.js')) body = String(body).replace('const API = "", CAPTCHA = "";', `const API = "${op.api ?? API}", CAPTCHA = "clave-publica";`);
      if (f.endsWith('opinar.html')) body = String(body).replace(`connect-src ${MARCA}`, 'connect-src ' + API);
      return r.fulfill({ contentType: TIPOS_MIME[path.extname(f)] || 'application/octet-stream', body });
    }
    if (u.host === 'giscus.app') {
      if (op.sinGiscus) return r.abort();
      return r.fulfill(u.pathname === '/client.js' ? { contentType: 'text/javascript', body: GISCUS } : { contentType: 'text/html; charset=utf-8', body: MARCO });
    }
    if (u.host === 'challenges.cloudflare.com') return op.sinCaptcha ? r.abort() : r.fulfill({ contentType: 'text/javascript', body: TURNSTILE });
    if (r.request().url().startsWith(API)) {
      const cors = { 'Access-Control-Allow-Origin': '*', 'Access-Control-Allow-Headers': 'content-type' };
      if (r.request().method() === 'OPTIONS') return r.fulfill({ status: 204, headers: cors });
      if (u.pathname === '/temas') return r.fulfill({ headers: cors, json: { falla: 12, idea: 13, consejo: 14, opinion: 15 } });
      e.mandado.push(r.request().postDataJSON());
      const x = e.responde();
      return x ? r.fulfill({ status: x.status, headers: cors, json: x.body }) : r.abort();
    }
    return r.abort();
  });
  await p.goto(WEB + 'opinar.html' + (op.cola || ''));
  return e;
}
const foto = async (p, n) => capturas && p.screenshot({ path: path.join(capturas, n + '.png'), fullPage: true });
const src = p => p.$$eval('#caja iframe', l => l.map(f => Object.fromEntries(new URL(f.src).searchParams)));
async function escribir(p, texto) { if (await p.isHidden('#form')) await p.click('#anonimo'); await p.fill('#texto', texto); }
const publicar = async p => { await p.click('#resolver'); await p.click('#publicar'); };
const texto = (p, s) => p.textContent(s);
const esperar = (p, s, re) => p.waitForFunction(([s, re]) => new RegExp(re).test(document.querySelector(s).textContent), [s, re.source]);

(async () => {
  const nav = await chromium.launch();

  // giscus: una conversación por pestaña e idioma, un solo iframe
  let e = await pagina(nav), p = e.p;
  await p.waitForSelector('#caja iframe');
  let n = 12;
  for (const tipo of ['falla', 'idea', 'consejo', 'opinion']) {
    await p.click('#tab-' + tipo);
    await p.waitForFunction(n => document.querySelector('#caja iframe')?.src.includes('term=' + n + '&'), n);
    const s = await src(p);
    assert.strictEqual(s.length, 1); assert.strictEqual(s[0].term, String(n++)); assert.strictEqual(s[0].mapping, 'number'); assert.strictEqual(s[0].lang, 'es');
    assert.strictEqual(s[0].repo, 'cristianalexiszabala-code/REX'); assert(!('category' in s[0]) && !('strict' in s[0]));
    assert(p.url().includes('tipo=' + tipo));
  }
  await p.focus('#tab-opinion'); await p.keyboard.press('ArrowRight'); assert.strictEqual(await p.getAttribute('#tab-falla', 'aria-selected'), 'true');
  await p.selectOption('.idi', 'pt'); await p.waitForFunction(() => document.querySelector('#caja iframe')?.src.includes('lang=pt'));
  await p.selectOption('.idi', 'es');
  await foto(p, '1-escritorio');

  // los 4 tipos con lo que se manda; sin captcha no sale nada
  for (const tipo of ['falla', 'idea', 'consejo', 'opinion']) {
    await p.click('#tab-' + tipo); await escribir(p, 'Un mensaje de prueba ' + tipo);
    await p.fill('#apodo', 'Ana'); await p.fill('#version', '0.48.0'); await p.selectOption('#so', 'linux');
    if (tipo === 'falla') { await p.fill('#juego', 'Stardew'); await p.click('#plegado summary'); await p.fill('#informe', 'informe x'); }
    if (tipo === 'opinion') await p.click('label[for=e4]');
    if (tipo === 'falla') { await p.click('#publicar'); assert.match(await texto(p, '#error'), /captcha/); assert.strictEqual(e.mandado.length, 0); await foto(p, '2-formulario-errores'); }
    await publicar(p); await p.waitForSelector('#gracias:not([hidden])');
    const m = e.mandado.at(-1);
    assert.deepStrictEqual(m, Object.assign({ tipo, texto: 'Un mensaje de prueba ' + tipo, so: 'linux', version: '0.48.0', apodo: 'Ana', botcheck: false, captcha: 'ficha-buena' },
      tipo === 'falla' ? { juego: 'Stardew', informe: 'informe x' } : {}, tipo === 'opinion' ? { estrellas: 4 } : {}));
    assert.strictEqual(await p.getAttribute('#enlace', 'href'), HILO);
    assert.strictEqual(await p.inputValue('#texto'), '');
  }
  assert.strictEqual(await p.evaluate(() => window.__resets), 4);
  await p.click('#otro'); await p.fill('#texto', 'corto'); await p.click('#publicar'); assert.match(await texto(p, '#error'), /10 letras/);
  assert.deepStrictEqual(e.errores, []); await e.ctx.close();

  // fallos: 429, 500, sin red, enlace ajeno; se conserva lo escrito
  e = await pagina(nav); p = e.p;
  await escribir(p, 'No abre el juego <img src=x onerror=alert(1)>');
  for (const [resp, re] of [
    [{ status: 429, body: { error: 'Espera <img src=x onerror=alert(2)>' } }, /Espera <img/],
    [{ status: 500, body: {} }, /servidor falló/],
    [null, /No hubo respuesta/],
    [{ status: 200, body: { enlace: 'https://malo.ejemplo/discussions/1' } }, /algo raro/],
    [{ status: 200, body: { enlace: 'javascript:alert(3)' } }, /algo raro/],
    [{ status: 200, body: { enlace: 'https://github.com/cristianalexiszabala-code/REX/discussions/../../../otro' } }, /algo raro/],
  ]) {
    e.responde = () => resp; await publicar(p); await esperar(p, '#error', re);
    assert(await p.isHidden('#gracias')); assert.match(await p.inputValue('#texto'), /No abre el juego/);
    assert.strictEqual(await texto(p, '#publicar'), 'Reintentar'); assert(await p.isVisible('#copiar'));
  }
  assert.strictEqual(await p.$$eval('main img', l => l.length), 0);
  await p.click('#copiar'); assert.match(await p.evaluate(() => navigator.clipboard.readText()), /No abre el juego/);
  await p.reload(); assert.match(await p.inputValue('#texto'), /No abre el juego/, 'se perdió el borrador');
  assert.deepStrictEqual(e.errores, []); await e.ctx.close();

  // lo que arma REX en la dirección; vuelta de GitHub
  const informe = '## Informe <img src=x onerror=alert(4)>\nlínea dos 100%';
  e = await pagina(nav, { cola: '?tipo=falla&v=0.48.0&so=windows#informe=' + encodeURIComponent(informe) }); p = e.p;
  assert.strictEqual(await p.inputValue('#informe'), informe); assert.strictEqual(await p.inputValue('#version'), '0.48.0'); assert.strictEqual(await p.inputValue('#so'), 'windows');
  assert(await p.isVisible('#form')); assert(!p.url().includes('#'));
  await p.click('#copiarInforme'); assert.strictEqual(await p.evaluate(() => navigator.clipboard.readText()), informe);
  await p.goto(WEB + 'opinar.html?tipo=idea&giscus=sesion1'); await p.waitForFunction(() => localStorage.getItem('giscus-session') === 'sesion1');
  assert.strictEqual(await p.getAttribute('#tab-idea', 'aria-selected'), 'true');
  await p.click('#tab-falla'); assert.strictEqual(await p.inputValue('#informe'), informe, 'el informe no siguió');
  await p.goto(WEB + 'opinar.html?tipo=<img>&v=<b>&so=raro');
  assert.strictEqual(await p.getAttribute('#tab-falla', 'aria-selected'), 'true'); assert.strictEqual(await p.inputValue('#version'), '0.48.0');
  assert.deepStrictEqual(e.errores, []); await e.ctx.close();

  // sin servidor puesto
  e = await pagina(nav, { api: '' }); p = e.p;
  await p.waitForSelector('#sinComentarios:not([hidden])'); assert.strictEqual(await p.$('#caja iframe'), null);
  await escribir(p, 'Un mensaje cualquiera'); assert.match(await texto(p, '#error'), /Todavía no se pueden/); assert(await p.isVisible('#copiar'));
  await p.click('#publicar'); assert.strictEqual(e.mandado.length, 0); assert(await p.isHidden('#gracias'));
  assert.deepStrictEqual(e.errores, []); await e.ctx.close();

  // giscus y captcha caídos
  e = await pagina(nav, { sinGiscus: true, sinCaptcha: true }); p = e.p;
  await p.waitForSelector('#sinComentarios:not([hidden])', { timeout: 15000 });
  await escribir(p, 'Un mensaje cualquiera'); await esperar(p, '#error', /No cargó el captcha/);
  await e.ctx.close();

  // celular de 360 px, sin desborde
  e = await pagina(nav, { ventana: { width: 360, height: 740 }, cola: '?tipo=falla&v=0.48.0&so=android' }); p = e.p;
  await p.waitForSelector('#caja iframe');
  for (const tipo of ['falla', 'opinion']) {
    await p.click('#tab-' + tipo); if (await p.isHidden('#form')) await p.click('#anonimo');
    if (tipo === 'falla') await p.click('#plegado summary');
    assert(await p.evaluate(() => document.documentElement.scrollWidth <= innerWidth), 'desborde en ' + tipo);
  }
  await foto(p, '3-celular-opiniones');
  assert.deepStrictEqual(e.errores, []); await e.ctx.close();

  await nav.close();
  console.log('OK');
})().catch(x => { console.error(x); process.exit(1); });
