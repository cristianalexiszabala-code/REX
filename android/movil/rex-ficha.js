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
    const atras = fondo || img, tipo = fondo ? "conFondo" : img ? "soloPortada" : "sinImagen";
    // Con fondo y sin portada no se ponen letras encima: taparían la imagen.
    const portada = img ? `<img data-g="p" src="${esc(img)}" alt="">` : fondo ? "" : esc(nombre.slice(0, 2).toUpperCase());
    return `<div class="fcCabeza ${tipo}">${atras ? `<img class="fcFondo" data-g="${fondo ? "f" : "p"}" src="${esc(atras)}" alt="">` : ""}
      ${portada ? `<span class="fcPortada">${portada}</span>` : ""}
      <div class="fcTitulo">${etiqueta ? `<span class="fcEtq">${esc(etiqueta)}</span>` : ""}<h2 data-no-traducir>${esc(nombre)}</h2></div>
      ${atras ? '<button class="fcVer" aria-label="Ver la imagen completa"><span aria-hidden="true">⤢</span></button>' : ""}</div>
      <dl class="fcDatos">${datos.map(([k, v]) => `<div data-d="${esc(k)}"${v ? "" : " hidden"}><dt>${esc(k)}</dt><dd>${esc(v || "")}</dd></div>`).join("")}</dl>`;
  }
  function dato(raiz, k, v) {
    const e = raiz.querySelector(`.fcDatos [data-d="${k}"]`);
    if (e && v) { e.querySelector("dd").textContent = v; e.hidden = false; }
  }

  const mio = () => window.RexIdioma?.actual || "es";
  // ¿Está en un idioma que la persona no eligió? Con idioma «» no se sabe y se deja como está.
  const ajena = s => !!s && s.fuente !== "mia" && !!s.idioma && s.idioma !== mio();
  /** Los párrafos en trozos de como mucho 700 letras (el PC acepta 1600 bytes), cortando entre frases. */
  function trozos(t) {
    const r = [];
    t.split("\n").forEach((l, i) => {
      let x = "";
      (l.match(/[^.!?。！？]+[.!?。！？]*\s*|[.!?。！？]+\s*/g) || [""]).forEach(f => {
        while (f.length > 700) { if (x) r.push([i, x]); x = ""; r.push([i, f.slice(0, 700)]); f = f.slice(700); }
        if ((x + f).length > 700) { r.push([i, x]); x = ""; }
        x += f;
      });
      r.push([i, x]);
    });
    return r;
  }
  /** Con el PC unido la traduce su traductor sin clave; si no, el que se configuró en «Traducir». */
  const puede = () => R.hayPC() || !!R.traductor?.();
  async function traducir(clave, s) {
    const destino = mio(), T = trozos(s.texto), van = T.filter(x => x[1].trim()), textos = van.map(x => x[1].trim());
    let l = null, fallo = "";
    if (R.hayPC()) {
      // El PC responde los mismos textos si no pudo: eso no es una traducción.
      l = await R.invoke("ui_traducir", { textos, origen: s.idioma, destino }, { tiempo: 60000 }).catch(x => { fallo = x; return null; });
      if (!Array.isArray(l) || l.length !== textos.length || l.every((t, i) => t === textos[i])) l = null;
    }
    const cfg = !l && R.traductor?.();
    if (cfg) l = await inv("sinopsis_trozos", { cfg, origen: s.idioma, destino, textos });
    if (!l) throw fallo || "No hay un traductor listo";
    const lineas = s.texto.split("\n").map(() => "");
    van.forEach((x, k) => { lineas[x[0]] += (lineas[x[0]] ? " " : "") + l[k].trim(); });
    return inv("sinopsis_traducida", { clave, sinopsis: { texto: lineas.join("\n"), fuente: s.fuente, enlace: s.enlace || "", idioma: "", traducida: true } });
  }

  /* ---- la copia grande: aparte de la lista, solo para la ficha y el visor ---- */
  const quitarGrande = clave => inv("grande_guardar", { clave, datos: null }).catch(() => {});
  /** Guarda la copia nítida de `bytes`. Si no puede, borra la que hubiera: nunca queda la vieja. */
  async function ponerGrande(clave, bytes) {
    try { await inv("grande_guardar", { clave, datos: await R.achicar(bytes, true, 1920, 1150000) }); }
    catch { await quitarGrande(clave); }
  }
  const borrarGrandes = clave => Promise.all([quitarGrande(clave + ":p"), quitarGrande(clave + ":f")]);
  const SACADAS = new Set(); // lo que ya se intentó sacar en esta sesión

  /** Cambia en la hoja `d` las imágenes chicas por las grandes y abre el visor al tocarlas.
      `sacar.p` / `sacar.f`: para un juego de antes, los bytes originales del arte automático.
      Devuelve la función que hay que llamar después de volver a armar el HTML. */
  function banner(d, clave, sacar = {}) {
    const urls = {}, pedidas = {};
    let visor = null, cerrada = false;
    const aplicar = () => {
      for (const k in urls) for (const raiz of [d, visor]) raiz?.querySelectorAll(`img[data-g="${k}"]`).forEach(i => { if (i.getAttribute("src") !== urls[k]) i.src = urls[k]; });
    };
    async function traer(k) {
      const c = `${clave}:${k}`;
      let b = await inv("grande_leer", { clave: c }).catch(() => null);
      if (!b && sacar[k] && !SACADAS.has(c)) {
        SACADAS.add(c);
        const original = await sacar[k]().catch(() => null);
        if (original) { await ponerGrande(c, original); b = await inv("grande_leer", { clave: c }).catch(() => null); }
      }
      if (!b || cerrada) return;
      const url = URL.createObjectURL(new Blob([b])), previa = new Image();
      previa.src = url;
      // Ya decodificada antes de ponerla: el cambio no parpadea.
      try { await previa.decode(); } catch { return URL.revokeObjectURL(url); }
      if (cerrada) return URL.revokeObjectURL(url);
      urls[k] = url;
      aplicar();
    }
    const poner = () => {
      aplicar();
      for (const k of ["f", "p"]) if (!pedidas[k] && d.querySelector(`.fcCabeza img[data-g="${k}"]`)) pedidas[k] = traer(k);
    };
    d.addEventListener("click", e => {
      if (!e.target.closest(".fcVer")) return;
      visor = ver(d.querySelector(".fcCabeza"));
      visor.addEventListener("close", () => (visor = null));
    });
    d.addEventListener("close", () => {
      cerrada = true;
      visor?.close();
      Object.values(urls).forEach(u => URL.revokeObjectURL(u));
    });
    return poner;
  }

  /** La imagen entera sobre negro. Tocarla alterna entre completa y ampliada (se arrastra). */
  function ver(cabeza) {
    const hay = [["f", "Fondo"], ["p", "Portada"]].map(([k, t]) => [k, t, cabeza.querySelector(`img[data-g="${k}"]`)?.getAttribute("src")]).filter(x => x[2]);
    const v = document.createElement("dialog");
    v.className = "verImagen" + (hay.length > 1 ? " conBarra" : "");
    v.setAttribute("aria-label", "Ver la imagen completa");
    v.innerHTML = `<div class="viZona" role="button" tabindex="0" aria-label="Ampliar o ajustar"><img data-g="${hay[0][0]}" src="${esc(hay[0][2])}" alt=""></div>
      ${hay.length > 1 ? `<div class="viBarra">${hay.map(([k, t], i) => `<button data-ver="${k}" aria-pressed="${!i}">${t}</button>`).join("")}</div>` : ""}
      <button class="viCerrar" aria-label="Cerrar">✕</button>`;
    const zona = v.querySelector(".viZona"), img = zona.querySelector("img");
    const completa = () => { zona.classList.remove("ampliada"); img.style.width = ""; };
    function alternar(x, y) {
      if (zona.classList.contains("ampliada")) return completa();
      // Lo que mide la imagen ajustada, y de ahí al doble y medio, centrada donde se tocó.
      const W = zona.clientWidth, H = zona.clientHeight, k = Math.min(W / img.naturalWidth, H / img.naturalHeight);
      if (!k || !isFinite(k)) return;
      const w = img.naturalWidth * k, h = img.naturalHeight * k;
      const fx = Math.min(1, Math.max(0, (x - (W - w) / 2) / w)), fy = Math.min(1, Math.max(0, (y - (H - h) / 2) / h));
      zona.classList.add("ampliada");
      img.style.width = Math.round(w * 2.5) + "px";
      zona.scrollLeft = fx * w * 2.5 - W / 2;
      zona.scrollTop = fy * h * 2.5 - H / 2;
    }
    v.onclick = e => {
      if (e.target.closest(".viCerrar")) return v.close();
      const k = e.target.closest("[data-ver]")?.dataset.ver;
      if (k) {
        completa();
        const de = cabeza.querySelector(`img[data-g="${k}"]`) || null, elegida = hay.find(x => x[0] === k);
        img.dataset.g = k;
        img.src = de?.getAttribute("src") || elegida[2];
        v.querySelectorAll("[data-ver]").forEach(b => b.setAttribute("aria-pressed", b.dataset.ver === k));
        return;
      }
      if (e.target.closest(".viZona")) { const r = zona.getBoundingClientRect(); alternar(e.clientX - r.left, e.clientY - r.top); }
    };
    zona.onkeydown = e => { if (e.key === "Enter" || e.key === " ") { e.preventDefault(); alternar(zona.clientWidth / 2, zona.clientHeight / 2); } };
    v.onclose = () => v.remove();
    document.body.appendChild(v);
    v.showModal();
    v.querySelector(".viCerrar").focus();
    return v;
  }

  const viva = caja => caja.isConnected && !!caja.closest("dialog[open]");
  const boton = (s, t, extra = "") => `<button class="${extra || "b"}" data-s="${s}">${t}</button>`;

  /** Llena `caja` con la sinopsis: lee la guardada y, si no hay, busca (con permiso la primera vez). */
  function sinopsis(caja, juego) {
    const { clave, id, nombre, consola } = juego;
    let abierta = false, traduciendo = false;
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
        <div class="fcPie">${/^https:\/\//.test(s.enlace || "") ? boton("enlace", de, "fcEnlace") : `<span>${de}</span>`}${s.traducida ? "<span>Traducida</span>" : ""}<button class="fcEnlace" data-s="escribir" aria-label="Escribir la sinopsis">✏️</button></div>
        ${ajena(s) ? (traduciendo ? '<p class="ayuda">Traduciendo…</p>' : boton("traducir", "🌐 Traducir")) : ""}`);
      // Se mide cuando ya está en pantalla: «Leer más» solo si el texto no cabe.
      requestAnimationFrame(() => {
        const p = caja.querySelector(".fcTexto"), mas = caja.querySelector(".fcMas");
        if (p && mas) mas.hidden = !abierta && p.scrollHeight <= p.clientHeight + 1;
      });
    };
    async function alMio(aMano) {
      const s = SABIDO.get(clave);
      if (!ajena(s) || traduciendo) return;
      if (!puede()) return aviso("Para traducirla, une REX a tu PC o pega tu clave en 🌐 Traducir de un juego RPG.");
      traduciendo = true; mostrar();
      let t = null;
      try { t = await traducir(clave, s); } catch (x) { if (aMano && viva(caja)) aviso("No pude traducirla: " + String(x), true); }
      traduciendo = false;
      // Mientras tanto pudo escribir la suya: esa manda.
      if (t && SABIDO.get(clave) === s) SABIDO.set(clave, t);
      if (viva(caja) && !caja.querySelector("textarea")) mostrar();
    }
    // Sola, únicamente con el PC: el otro traductor gasta la cuota de la persona.
    const listo = () => { mostrar(); if (R.hayPC() && ajena(SABIDO.get(clave))) alMio(false); };
    /** La que trae el juego está en otro idioma: si ya dio permiso, mira si hay una en el suyo. */
    async function mejor(s) {
      if (s.fuente === "juego" && ajena(s) && localStorage.getItem("rex.sinopsis") === "1") {
        const otra = await inv("sinopsis_buscar", { nombre, clave, consola, idioma: mio(), soloSuyo: true }).catch(() => null);
        if (otra && SABIDO.get(clave) === s) SABIDO.set(clave, otra);
        if (!viva(caja) || caja.querySelector("textarea")) return;
      }
      listo();
    }
    const ofrecer = () => pintar(`${boton("buscar", "🔎 Buscar sinopsis en internet", "b ancho")}${AYUDA}${boton("escribir", "✏️ Escribirla", "fcEnlace")}`);
    async function buscar() {
      pintar('<p class="ayuda">Buscando sinopsis…</p>');
      let p = BUSCANDO.get(clave);
      if (!p) {
        p = inv("sinopsis_buscar", { nombre, clave, consola, idioma: mio() })
          .then(s => { SABIDO.set(clave, s || null); }).finally(() => BUSCANDO.delete(clave));
        BUSCANDO.set(clave, p);
      }
      try { await p; } catch {
        if (viva(caja)) pintar(`<p class="ayuda">No pude buscar. Revisa tu internet.</p><div class="fila">${boton("escribir", "✏️ Escribirla")}${boton("buscar", "Buscar otra vez")}</div>`);
        return;
      }
      if (viva(caja)) listo();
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
      if (a === "traducir") alMio(true);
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
      if (!s) return seguir();
      mostrar(); mejor(s);
    });
  }

  const fecha = s => (s ? new Date(s * 1000).toLocaleDateString(window.RexIdioma?.actual || "es", { day: "numeric", month: "short", year: "numeric" }) : "");
  window.REX_FICHA = { cabeza, dato, sinopsis, fecha, banner, ponerGrande, quitarGrande, borrarGrandes };
})();
