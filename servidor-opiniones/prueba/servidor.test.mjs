// npm test: corre el servidor de verdad en local (miniflare) con GitHub y el captcha simulados.
import test from "node:test";
import assert from "node:assert/strict";
import { generateKeyPairSync, createVerify } from "node:crypto";
import { Miniflare, Response } from "miniflare";
import { armarComentario, leerMensaje, plano } from "../src/mensaje.js";

const { privateKey, publicKey } = generateKeyPairSync("rsa", { modulusLength: 2048 });
const pem = privateKey.export({ type: "pkcs1", format: "pem" }); // como la entrega GitHub
const publicados = [], creados = [];
let caido = false;
async function internet(r) {
  const u = new URL(r.url), a = (r.headers.get("Authorization") || "").replace("Bearer ", "");
  if (u.hostname === "challenges.cloudflare.com") { const { response } = await r.json(); return Response.json({ success: response !== "malo", hostname: response === "ajeno" ? "otro.sitio" : "sitio.prueba" }); }
  assert.equal(u.hostname, "api.github.com");
  if (caido) return Response.json({ message: "secreto interno" }, { status: 502 });
  if (u.pathname !== "/graphql") {
    const [c, p, f] = a.split(".");
    assert.ok(createVerify("RSA-SHA256").update(c + "." + p).verify(publicKey, f, "base64url"), "firma del JWT");
    assert.equal(JSON.parse(Buffer.from(p, "base64url")).iss, "77");
    if (u.pathname === "/repos/duena/REX/installation") return Response.json({ id: 5 });
    assert.equal(u.pathname, "/app/installations/5/access_tokens");
    assert.deepEqual(await r.json(), { repositories: ["REX"], permissions: { discussions: "write" } });
    return Response.json({ token: "pase", expires_at: new Date(Date.now() + 3600e3).toISOString() });
  }
  assert.equal(a, "pase");
  const { query, variables: v } = await r.json();
  if (query.includes("discussionCategories")) return Response.json({ data: { repository: { id: "R", discussionCategories: { nodes: [{ id: "G", slug: "general" }, { id: "A", slug: "announcements" }] } } } });
  if (query.includes("discussions(")) return Response.json({ data: { repository: { discussions: { nodes: [{ id: "D9", number: 9, title: "Ideas para REX" }] } } } });
  if (query.includes("createDiscussion")) { creados.push(v.i.title); assert.equal(v.i.categoryId, "A"); const n = 20 + creados.length; return Response.json({ data: { createDiscussion: { discussion: { id: "D" + n, number: n, title: v.i.title } } } }); }
  publicados.push(v.i); return Response.json({ data: { addDiscussionComment: { comment: { url: "https://github.com/duena/REX/discussions/9#c1" } } } });
}
const mf = new Miniflare({
  modules: true, modulesRules: [{ type: "ESModule", include: ["**/*.js"] }], scriptPath: "src/index.js", compatibilityDate: "2025-01-01", d1Databases: ["DB"],
  bindings: { BOT_APP_ID: "77", BOT_LLAVE: pem, TURNSTILE_SECRETO: "x", REPO: "duena/REX", ORIGEN: "https://sitio.prueba", PAUSADO: "0" }, outboundService: internet,
});
test.after(() => mf.dispose());
let ip = 0;
async function pedir(ruta, cuerpo, de = "10.0.0." + ++ip) {
  const r = await mf.dispatchFetch("http://x" + ruta, { method: cuerpo === undefined ? "GET" : "POST", headers: { "CF-Connecting-IP": de }, body: cuerpo === undefined ? undefined : typeof cuerpo === "string" ? cuerpo : JSON.stringify(cuerpo) });
  return { s: r.status, cors: r.headers.get("access-control-allow-origin"), ...(await r.json()) };
}
const base = { tipo: "idea", texto: "Me gusta mucho REX", so: "windows", version: "0.48.0", apodo: "Ana", captcha: "ok" };

test("si GitHub falla no se cuenta nada interno, y luego se recupera", async () => {
  caido = true; const r = await pedir("/comentar", base); caido = false;
  assert.equal(r.s, 500); assert.ok(!JSON.stringify(r).includes("secreto"));
});
test("busca las conversaciones y crea solo las que faltan", async () => {
  const r = await pedir("/temas");
  assert.equal(r.s, 200); assert.equal(r.idea, 9); assert.deepEqual(creados, ["Errores de REX", "Consejos sobre REX", "Opiniones de REX"]);
  assert.equal(r.cors, "https://sitio.prueba");
  await pedir("/temas"); assert.equal(creados.length, 3);
});
test("publica en la conversación que toca", async () => {
  const r = await pedir("/comentar", base);
  assert.equal(r.s, 200); assert.match(r.enlace, /^https:\/\/github\.com\//);
  assert.equal(publicados.at(-1).discussionId, "D9"); assert.match(publicados.at(-1).body, /^\*\*Anónimo\*\* \(se firma «Ana»\) · REX 0\.48\.0 · Windows\n\nMe gusta/);
});
test("captcha, trampa, datos malos y exceso no publican", async () => {
  const antes = publicados.length;
  for (const m of [{ captcha: "malo" }, { captcha: "ajeno" }, { captcha: "" }, { captcha: 1 }, { botcheck: true }, { tipo: "x" }, { texto: "corto" }, { texto: { a: 1 } }, { texto: "a".repeat(5001) }, { apodo: "a".repeat(41) }])
    assert.equal((await pedir("/comentar", { ...base, ...m })).s, 400, JSON.stringify(m).slice(0, 60));
  for (const m of ["no es json", "null", "[]"]) assert.equal((await pedir("/comentar", m)).s, 400);
  assert.equal((await pedir("/comentar", "a".repeat(130000))).s, 413); assert.equal((await pedir("/nada")).s, 404);
  assert.equal(publicados.length, antes);
  const r = await Promise.all(Array.from({ length: 8 }, () => pedir("/comentar", base, "8.8.8.8")));
  assert.deepEqual(r.map(x => x.s).sort(), [200, 200, 200, 200, 200, 429, 429, 429]);
});
test("el texto sale sin efectos", () => {
  const t = plano("Hola @maria mira #12 GH-3 https://malo.com www.malo.com <img src=x onerror=1> ![a](http://b) **x** `c`\n    # título");
  assert.ok(!/@\w|#\d|:\/\/|:\\\/|www\\?\.|GH\\?-3/.test(t), t);
  assert.ok(!/(^|[^\\])[<>[\]*`!]/.test(t), t);
  const c = armarComentario(leerMensaje({ ...base, tipo: "falla", apodo: "**@qol**", juego: "<b>", informe: "```\n</details>\n````\nC:\\Users\\Cristian Z\\x yo@mail.com ghp_ABCDEFGHIJKLMNOP" }));
  assert.match(c, /`````text\n```\n<\/details>\n````\n/); assert.ok(!/Cristian|yo@mail|ghp_/.test(c), c); assert.ok(!c.includes("**@"), c);
  assert.match(armarComentario(leerMensaje({ ...base, tipo: "opinion", estrellas: 4 })), /★★★★☆/);
});
