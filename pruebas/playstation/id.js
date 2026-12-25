// El nombre con que se guardan partidas y trucos (idPara de rex-play.js). node pruebas/playstation/id.js
const assert = require("assert"), fs = require("fs"), path = require("path");
const js = fs.readFileSync(path.join(__dirname, "../../android/movil/rex-play.js"), "utf8");
const idPara = eval(`(${js.match(/function idPara\(j, ids\) \{[\s\S]*?\n  \}/)[0]})`);
const ids = {};
const abrir = (nombre, uri, bytes, serie = "") => (ids[uri] = ids[uri] || idPara({ nombre, uri, bytes, serie }, ids)).id;

// El mismo archivo desde dos carpetas: el mismo nombre.
assert.equal(abrir("FIFA 99.chd", "content://d/Download%2FFIFA%2099.chd", 500), "FIFA 99");
assert.equal(abrir("FIFA 99.chd", "content://d/tree/Juegos%2FFIFA%2099.chd", 500), "FIFA 99");
// Otro juego que se llama igual: por tamaño, también si se mueve.
assert.equal(abrir("FIFA 99.chd", "file:///a/FIFA%2099.chd", 700), "FIFA 99 (700)");
assert.equal(abrir("FIFA 99.chd", "file:///b/FIFA%2099.chd", 700), "FIFA 99 (700)");
// EBOOT: serie; si no, carpeta y tamaño.
assert.equal(abrir("EBOOT.PBP", "file:///j/x/EBOOT.PBP", 10, "SLUS-00594"), "SLUS-00594");
assert.equal(abrir("EBOOT.PBP", "file:///j/GAME/EBOOT.PBP", 10), "GAME 10");
assert.equal(abrir("EBOOT.PBP", "file:///k/GAME/EBOOT.PBP", 20), "GAME 20");
console.log("ok");
