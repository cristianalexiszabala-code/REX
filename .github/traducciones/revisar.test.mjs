// node --test .github/traducciones/
import { test } from "node:test";
import assert from "node:assert/strict";
import { gzipSync, gunzipSync } from "node:zlib";
import { enlace, revisar, reconciliar, repetidas, cabe, principal } from "./revisar.mjs";

const huella = i => i.toString(16).padStart(16, "0");
const archivo = (cambio = {}, datos = {}) => ({
  formato: 1,
  datos: { juego: "Mi juego", version_juego: "1.0", motor: "RPG Maker MV", origen: "en", destino: "es", herramienta: "", autor: "Ana", notas: "a\nb", textos: 999, fecha: 5, rex: "0.49.0", contacto: "x@y", version_parche: "2", ...datos },
  total: 40, muestra: [huella(1)], textos: Object.fromEntries(Array.from({ length: 30 }, (_, i) => [huella(i), `Línea ${i}`])), ...cambio,
});
const gz = o => gzipSync(JSON.stringify(o));
const url = n => `https://github.com/user-attachments/files/${n}/traduccion-mi-juego-es.json.gz`;
const issue = (number, body = url(number), title = "[Traducción] Mi juego (en → es)") => ({ number, body, title, user: { login: "ana" }, updated_at: "t" });

test("archivo bueno: sale limpio", () => {
  const r = revisar(gz(archivo()));
  const a = JSON.parse(gunzipSync(r.gz));
  assert.equal(a.datos.textos, 30);
  assert.equal(a.datos.contacto, undefined);
  assert.equal(a.datos.version_parche, undefined);
  assert.equal(r.bytes, r.gz.length);
  assert.match(r.sha, /^[0-9a-f]{64}$/);
});

test("archivos malos", () => {
  const malos = {
    bomba: gzipSync(Buffer.alloc((200 << 20) + 1, 32)),
    roto: Buffer.from("no"),
    "clave de más": gz(archivo({ extra: 1 })),
    "clave de más en datos": gz(archivo({}, { extra: 1 })),
    formato: gz(archivo({ formato: 2 })),
    "idioma raro": gz(archivo({}, { destino: "es; rm -rf" })),
    "control en el nombre": gz(archivo({}, { juego: "a\u0000b" })),
    "nombre largo": gz(archivo({}, { juego: "a".repeat(121) })),
    "huella mala": gz(archivo({ muestra: ["zz"] })),
    "pocos textos": gz(archivo({ textos: { [huella(1)]: "a" } })),
    "clave de texto": gz(archivo({ textos: { ...archivo().textos, x: "a" } })),
    "texto vacío": gz(archivo({ textos: { ...archivo().textos, [huella(1)]: "" } })),
    "total corto": gz(archivo({ total: 3 })),
  };
  for (const [nombre, b] of Object.entries(malos)) assert.throws(() => revisar(b), Error, nombre);
});

test("enlace: solo adjuntos de GitHub, el último", () => {
  assert.equal(enlace(`[a](${url(1)})\n[b](${url(2)})`), url(2));
  for (const u of ["https://mal.com/user-attachments/files/1/a.json.gz", "http://github.com/user-attachments/files/1/a.json.gz",
    "https://github.com.mal.com/user-attachments/files/1/a.json.gz", "https://github.com/user-attachments/files/1/a.zip", url(1) + "?x=1", null])
    assert.equal(enlace(u), "", String(u));
});

test("título sin marca se ignora y cerrar quita", () => {
  const r = reconciliar([issue(1, url(1), "Algo falla")], { 2: { enlace: url(2), error: "" } }, new Set([2]));
  assert.deepEqual(r.bajar, []);
  assert.deepEqual(r.quitar, [2]);
});

test("no vuelve a bajar lo ya visto, sí lo cambiado", () => {
  const estado = { 1: { enlace: url(1), error: "" }, 2: { enlace: url(2), error: "mal" }, 3: { enlace: url(9), error: "" }, 4: { enlace: url(4), error: "tope" } };
  const r = reconciliar([1, 2, 3, 4, 5].map(n => issue(n)), estado, new Set([1, 3]));
  assert.deepEqual(r.bajar.map(x => x.issue.number), [3, 4, 5]);
});

test("republicar reemplaza y hay un tope por persona", () => {
  const e = (id, juego, quien = "ana") => ({ id, publicado_por: quien, datos: { juego, origen: "en", destino: "es" } });
  assert.deepEqual(repetidas([e(1, "Mi Juego!"), e(2, "mi juego"), e(3, "mi juego", "beto")]), [1]);
  const muchas = Array.from({ length: 40 }, (_, i) => e(i + 1, "j" + i));
  assert.equal(cabe(muchas, e(50, "otro")), false);
  assert.equal(cabe(muchas, e(50, "j3")), true);
  assert.equal(cabe(muchas, e(50, "otro", "beto")), true);
});

// GitHub de mentira: rama, árbol, blobs e issues en memoria.
test("de punta a punta: publica, no repite, reemplaza y quita", async () => {
  const blobs = new Map(), comentarios = [], cerrados = [];
  let abiertos = [issue(1)], cabeza = null, arbol = new Map(), commits = 0, pendiente = null;
  const json = (o, status = 200) => new Response(typeof o === "string" ? o : JSON.stringify(o), { status });
  const blob = c => { const sha = "b" + blobs.size; blobs.set(sha, c); return sha; };
  const original = globalThis.fetch;
  globalThis.fetch = async (u, { method = "GET", body } = {}) => {
    if (u.startsWith("https://github.com/")) return new Response(gz(archivo()));
    const ruta = u.replace("https://api.github.com/repos/o/r/", ""), b = body && JSON.parse(body);
    if (ruta.startsWith("issues?")) return json(abiertos);
    if (ruta === "git/ref/heads/traducciones") return cabeza ? json({ object: { sha: cabeza } }) : json({}, 404);
    if (ruta.startsWith("git/commits/")) return json({ tree: { sha: "arbol" } });
    if (ruta.startsWith("git/trees/")) return json({ tree: [...arbol].map(([path, sha]) => ({ path, sha })) });
    if (ruta.startsWith("git/blobs/")) return json(blobs.get(ruta.slice(10)));
    if (ruta === "git/blobs") return json({ sha: blob(b.content) });
    if (ruta === "git/trees") {
      pendiente = new Map(arbol);
      for (const f of b.tree) if (f.content !== undefined) pendiente.set(f.path, blob(f.content)); else if (f.sha) pendiente.set(f.path, f.sha); else pendiente.delete(f.path);
      return json({ sha: "arbol" });
    }
    if (ruta === "git/commits") return json({ sha: "c" + ++commits });
    if (ruta.startsWith("git/refs")) { cabeza = b.sha; arbol = pendiente; return json({}); }
    if (ruta.endsWith("/comments")) { comentarios.push([+ruta.split("/")[1], b.body]); return json({}); }
    if (method === "PATCH") { cerrados.push(+ruta.split("/")[1]); abiertos = abiertos.filter(i => i.number !== cerrados.at(-1)); return json({}); }
    throw new Error("sin simular " + ruta);
  };
  process.env.GITHUB_REPOSITORY = "o/r";
  const indice = () => JSON.parse(blobs.get(arbol.get("indice.json"))).entradas.map(e => e.id);
  try {
    await principal();
    assert.deepEqual(indice(), [1]);
    assert.ok(arbol.has("t/1.json.gz"));
    assert.equal(comentarios.length, 1);
    await principal();
    assert.equal(commits, 1, "sin cambios no hay commit");
    assert.equal(comentarios.length, 1);
    abiertos = [issue(1), issue(2)];
    await principal();
    assert.deepEqual(indice(), [2]);
    assert.deepEqual(cerrados, [1]);
    assert.ok(!arbol.has("t/1.json.gz"));
    abiertos = [issue(2, "sin nada")];
    await principal();
    assert.deepEqual(indice(), [2], "si el arreglo falla sigue la anterior");
    abiertos = [];
    await principal();
    assert.deepEqual(indice(), []);
    assert.ok(!arbol.has("t/2.json.gz"));
  } finally { globalThis.fetch = original; }
});
