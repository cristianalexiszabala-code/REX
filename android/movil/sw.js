// REX móvil: guarda la interfaz para que abra al instante. La API nunca se guarda. CAZU
const C = "rex-movil-v51", ARCH = ["./", "index.html", "app.css", "app.js", "rex-ficha.js", "telefono.js", "rex-pase.js", "enlace.js", "rex-celular.js", "rex-logros.js", "verpc.js", "apps.js", "rex-play.js", "rex-tutorial.js", "rex-movil-diseno.css", "rex-movil-diseno.js", "rex-movil-ajustes.js", "rex-fiestas.js", "rex-navidad.js", "rex-lanzamiento.js", "rex-movil-idiomas.js", "rex-idioma.js", "rex-mascota.js", "icono.png"];
self.addEventListener("install", e => e.waitUntil(caches.open(C).then(c => c.addAll(ARCH)).then(() => self.skipWaiting())));
self.addEventListener("activate", e => e.waitUntil(caches.keys().then(k => Promise.all(k.filter(x => x !== C).map(x => caches.delete(x))))));
self.addEventListener("fetch", e => {
  if (new URL(e.request.url).pathname.startsWith("/api/")) return;
  e.respondWith(fetch(e.request).then(r => { const copia = r.clone(); caches.open(C).then(c => c.put(e.request, copia)); return r; }).catch(() => caches.match(e.request)));
});
