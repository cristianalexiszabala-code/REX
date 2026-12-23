// Convierte el resultado de probar.js en un informe para leer sin saber de programación. CAZU
const PASOS = { reconocer: 'Lo reconoce', abrir: 'Abre y cierra', traducir: 'Traduce', partida: 'Cambia la partida', menu: 'Pone el menú de trucos', dentro: 'Los cambios salen en el juego', deshacer: 'Deshacer deja todo igual' };
const DIB = { bien: '✅', mal: '❌', no: '➖' };
module.exports = D => {
  const malos = D.resultados.flatMap(r => r.pasos.filter(p => p.estado === 'mal').map(p => ({ r, p })));
  const nos = D.resultados.flatMap(r => r.pasos.filter(p => p.estado === 'no').map(p => ({ r, p })));
  const bien = D.resultados.flatMap(r => r.pasos).filter(p => p.estado === 'bien').length;
  const celda = (r, k) => { const p = r.pasos.find(p => p.paso === k); return p ? DIB[p.estado] : ''; };
  return [
    `# REX ${D.version} probado en ${D.sistema}`, '',
    malos.length ? `**Hay ${malos.length} cosa(s) por arreglar.** Otras ${bien} salieron bien.` : `**Todo lo que se pudo probar salió bien** (${bien} pruebas).`,
    D.vivo ? '' : '\n**REX se cerró solo durante la prueba.**', '',
    '| Juego | ' + Object.values(PASOS).join(' | ') + ' |', '|---|' + ':-:|'.repeat(Object.keys(PASOS).length),
    ...D.resultados.map(r => `| ${r.nombre} | ${Object.keys(PASOS).map(k => celda(r, k)).join(' | ')} |`), '',
    '✅ bien · ❌ falla · ➖ no se pudo probar · vacío: no aplica a ese juego', '',
    ...(malos.length ? ['## Qué falló', '', ...malos.map(({ r, p }) => `- **${r.nombre}, ${PASOS[p.paso].toLowerCase()}:** ${p.nota}`), ''] : []),
    ...(nos.length ? ['## Qué no se pudo probar', '', ...nos.map(({ r, p }) => `- **${r.nombre}, ${PASOS[p.paso].toLowerCase()}:** ${p.nota}`), ''] : []),
    ...(D.errores.length ? ['## Errores de la ventana de REX', '', ...[...new Set(D.errores)].map(e => '- ' + e), ''] : []),
    '## Detalle', '', ...D.resultados.flatMap(r => [`**${r.nombre}**`, ...r.pasos.map(p => `- ${DIB[p.estado]} ${PASOS[p.paso]}: ${p.nota}`), '']),
    `Los juegos son de muestra (libres o hechos para esto) y el traductor es de mentira: no gasta claves ni créditos. Duró ${D.minutos} min.`, '',
  ].join('\n');
};
