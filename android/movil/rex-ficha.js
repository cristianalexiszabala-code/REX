// REX móvil · la ficha de un juego: cabecera con sus datos y la sinopsis. Firmado: CAZU
"use strict";
(() => {
  const R = window.REX;
  if (!R || !R.TAURI) return;
  const { esc, aviso } = R;
  const inv = (c, a) => R.TAURI.core.invoke(c, a);
  const AYUDA = '<p class="ayuda">REX manda solo el nombre del juego a Steam, Wikipedia o VNDB.</p>';
  const DE = { juego: "Del propio juego", mia: "Escrita por ti", Steam: "De Steam", Wikipedia: "De Wikipedia", VNDB: "De VNDB" };
  // Lo ya leído o buscado mientras REX siga abierto (null = no se encontró) y lo que está en camino.
  const SABIDO = new Map(), BUSCANDO = new Map();

  /** HTML de la cabecera. Un dato vacío queda oculto hasta que `dato()` lo llene. */
  function cabeza({ img, fondo, nombre, etiqueta, datos }) {
    const atras = fondo || img;
    return `<div class="fcCabeza">${atras ? `<img class="fcFondo" src="${esc(atras)}" alt="">` : ""}
      <span class="fcPortada">${img ? `<img src="${esc(img)}" alt="">` : esc(nombre.slice(0, 2).toUpperCase())}</span>
      <div class="fcTitulo">${etiqueta ? `<span class="fcEtq">${esc(etiqueta)}</span>` : ""}<h2 data-no-traducir>${esc(nombre)}</h2></div></div>
      <dl class="fcDatos">${datos.map(([k, v]) => `<div data-d="${esc(k)}"${v ? "" : " hidden"}><dt>${esc(k)}</dt><dd>${esc(v || "")}</dd></div>`).join("")}</dl>`;
  }
  function dato(raiz, k, v) {
    const e = raiz.querySelector(`.fcDatos [data-d="${k}"]`);
    if (e && v) { e.querySelector("dd").textContent = v; e.hidden = false; }
  }

  const viva = caja => caja.isConnected && !!caja.closest("dialog[open]");
  const boton = (s, t, extra = "") => `<button class="${extra || "b"}" data-s="${s}">${t}</button>`;

  /** Llena `caja` con la sinopsis: lee la guardada y, si no hay, busca (con permiso la primera vez). */
  function sinopsis(caja, juego) {
    const { clave, id, nombre, consola } = juego;
    let abierta = false;
    const pintar = (html) => { caja.className = "fcSinopsis"; caja.innerHTML = html; };
    const mostrar = () => {
      const s = SABIDO.get(clave);
      if (!s) {
        pintar(`<p class="ayuda">No encontré la sinopsis de este juego.</p><div class="fila">${boton("escribir", "✏️ Escribirla")}${boton("buscar", "Buscar otra vez")}</div>`);
        return;
      }
      const de = DE[s.fuente] || "";
      pintar(`<p class="fcTexto${abierta ? " abierta" : ""}" data-no-traducir>${esc(s.texto)}</p>
        ${boton("mas", abierta ? "Leer menos" : "Leer más", "fcEnlace fcMas")}
        <div class="fcPie">${/^https:\/\//.test(s.enlace || "") ? boton("enlace", de, "fcEnlace") : `<span>${de}</span>`}<button class="fcEnlace" data-s="escribir" aria-label="Escribir la sinopsis">✏️</button></div>`);
      // Se mide cuando ya está en pantalla: «Leer más» solo si el texto no cabe.
      requestAnimationFrame(() => {
        const p = caja.querySelector(".fcTexto"), mas = caja.querySelector(".fcMas");
        if (p && mas) mas.hidden = !abierta && p.scrollHeight <= p.clientHeight + 1;
      });
    };
    const ofrecer = () => pintar(`${boton("buscar", "🔎 Buscar sinopsis en internet", "b ancho")}${AYUDA}${boton("escribir", "✏️ Escribirla", "fcEnlace")}`);
    async function buscar() {
      pintar('<p class="ayuda">Buscando sinopsis…</p>');
      let p = BUSCANDO.get(clave);
      if (!p) {
        p = inv("sinopsis_buscar", { nombre, clave, consola, idioma: window.RexIdioma?.actual || "es" })
          .then(s => { SABIDO.set(clave, s || null); }).finally(() => BUSCANDO.delete(clave));
        BUSCANDO.set(clave, p);
      }
      try { await p; } catch {
        if (viva(caja)) pintar(`<p class="ayuda">No pude buscar. Revisa tu internet.</p><div class="fila">${boton("escribir", "✏️ Escribirla")}${boton("buscar", "Buscar otra vez")}</div>`);
        return;
      }
      if (viva(caja)) mostrar();
    }
    const seguir = () => (localStorage.getItem("rex.sinopsis") === "1" ? buscar() : ofrecer());
    function escribir() {
      const s = SABIDO.get(clave);
      pintar(`<textarea class="fcCampo" rows="6" maxlength="3000" aria-label="Sinopsis" placeholder="Escribe de qué va el juego…"></textarea>
        <div class="fila">${boton("guardar", "Guardar", "b primario")}${boton("volver", "Cancelar")}</div>`);
      const t = caja.querySelector("textarea");
      t.value = s?.texto || "";
      t.focus();
    }
    caja.onclick = async e => {
      const a = e.target.closest("[data-s]")?.dataset.s;
      if (a === "buscar") { localStorage.setItem("rex.sinopsis", "1"); buscar(); }
      if (a === "mas") { abierta = !abierta; mostrar(); }
      if (a === "escribir") escribir();
      if (a === "volver") SABIDO.has(clave) ? mostrar() : seguir();
      if (a === "enlace") inv("plugin:opener|open_url", { url: SABIDO.get(clave).enlace }).catch(x => aviso(String(x), true));
      if (a === "guardar") {
        const texto = caja.querySelector("textarea").value.trim();
        try {
          const s = await inv("sinopsis_guardar", { clave, texto });
          if (s) SABIDO.set(clave, s); else SABIDO.delete(clave);
          if (viva(caja)) s ? mostrar() : seguir();
        } catch (x) { aviso(String(x), true); }
      }
    };
    if (SABIDO.has(clave)) return mostrar();
    inv("sinopsis_leer", { clave, id: id ?? null }).catch(() => null).then(s => {
      if (s) SABIDO.set(clave, s);
      if (!viva(caja)) return;
      s ? mostrar() : seguir();
    });
  }

  const fecha = s => (s ? new Date(s * 1000).toLocaleDateString(window.RexIdioma?.actual || "es", { day: "numeric", month: "short", year: "numeric" }) : "");
  window.REX_FICHA = { cabeza, dato, sinopsis, fecha };
})();
