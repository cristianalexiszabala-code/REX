// Traductor de mentira para las pruebas: no usa internet, claves ni créditos.
// Contesta como una IA compatible con OpenAI y solo antepone «Ñá » (con tilde y eñe, a propósito). CAZU
const http = require('http');
const MARCA = 'Ñá ';
const traducir = t => MARCA + t;
const arrancar = () => new Promise(ok => {
  const s = http.createServer((q, r) => {
    let b = ''; q.setEncoding('utf8'); q.on('data', d => b += d).on('end', () => {
      try {
        const { lines } = JSON.parse(JSON.parse(b).messages.at(-1).content);
        const translations = Object.fromEntries(Object.entries(lines).map(([k, t]) => [k, traducir(t)]));
        s.pedidos++; s.lineas.push(...Object.values(lines)); r.setHeader('content-type', 'application/json');
        r.end(JSON.stringify({ choices: [{ message: { content: JSON.stringify({ translations }) } }] }));
      } catch (e) { r.statusCode = 400; r.end(String(e)); }
    });
  });
  s.pedidos = 0; s.lineas = [];
  s.listen(0, '127.0.0.1', () => ok({ servidor: s, cfg: { tipo: 'openai', url: `http://127.0.0.1:${s.address().port}/v1`, modelo: 'traductor-de-prueba', clave: 'no-es-una-clave', lote: 20 } }));
});
module.exports = { arrancar, traducir, MARCA };
