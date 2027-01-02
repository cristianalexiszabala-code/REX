// REX · Copyright (C) 2026 CAZU · Licencia GPL-3.0-or-later (ver LICENSE).
// Subtítulos y doblaje de las voces del juego: tarjeta en «Traducir», debajo de la de la pantalla.
// Lo pesado está en src-tauri/src/voces.rs. Nunca se enciende solo al abrir REX.
(function (root) {
  "use strict";
  const pag = document.getElementById("pag-traducir");
  if (!pag || !root.__TAURI__) return;
  const S = root.RexSala, { $, $$, esc, tr, inv } = S.u, mal = e => root.aviso(String(e), "var(--bad)");
  const VOCES = [["ja", "Japonés", 489], ["en", "Inglés", 108]];
  // El modelo de doblaje habla estos (el chino no).
  const HABLA = "en ko ja ar bg cs da de el es et fi fr hi hr hu id it lt lv nl pl pt ro ru sk sl sv tr uk vi".split(" ");
  const VOZ = [["auto", "Una por personaje"], ["mujer", "Mujer"], ["hombre", "Hombre"],
    ...[4, 2, 0, 3, 1].map((s, i) => [String(s), `Mujer ${i + 1}`]), ...[6, 9, 7, 8, 5].map((s, i) => [String(s), `Hombre ${i + 1}`])];
  const trPref = () => { try { return JSON.parse(localStorage.getItem("rex-trad")) || {}; } catch (e) { return {}; } };
  const guardado = (() => { try { return JSON.parse(localStorage.getItem("rex-voces")) || {}; } catch (e) { return {}; } })();
  const P = Object.assign({ origen: trPref().origen === "en" ? "en" : "ja", destino: trPref().destino || "es", con: "local", arriba: false, original: false,
    doblar: false, voz: "auto", juego: 30, subtitulos: true,
    atajo: { ctrl: false, alt: true, shift: false, c: 86, n: "Alt+V" } }, guardado);
  const guardar = () => localStorage.setItem("rex-voces", JSON.stringify(P));
  // `baja` y `fallos` van por modelo: "ja", "en" o "doblaje".
  let estado = null, t = null, ocupado = false, probando = false;
  const baja = {}, fallos = {};
  const habla = () => HABLA.includes(String(P.destino).split("-")[0]);

  function proveedor() {
    if (P.con === "local") return { tipo: "local", url: "", modelo: "", lote: 64 };
    return root.faltaClave() ? null : root.configTr();
  }
  async function encender() {
    const p = proveedor(); if (!p) return false;
    const { origen, destino, atajo, arriba, original, voz, juego } = P;
    // Sin la voz bajada (o con un idioma que no habla) se queda en subtítulos.
    const doblar = P.doblar && habla() && !!estado?.modelos.doblaje;
    try { await inv("voces_encender", { cfg: { proveedor: p, origen, destino, atajo, arriba, original, doblar, voz, juego, sin_subtitulos: !P.subtitulos } }); return true; }
    catch (e) { mal(e); return false; }
  }
  async function apagar() { try { await inv("voces_apagar"); } catch (e) { mal(e); } }
  async function leerEstado() { try { estado = await inv("voces_estado"); } catch (e) { estado = null; } return estado; }

  const mb = n => Math.round(n / 1e6);

  // La caja de descarga de un modelo: la misma para el que oye y para la voz del doblaje.
  const caja = `<p data-falta-txt></p><button class="boton sec" type="button" data-bajar></button>
        <div class="rv-avance" data-avance hidden><progress max="1" aria-label="${esc(tr("Descargando…"))}"></progress><span data-avance-txt data-no-traducir></span></div>
        <p class="rv-error" data-error role="alert" hidden></p>`;
  function pintarCaja(c, cual, megas, texto) {
    const hay = estado.modelos[cual], bajando = !!estado.descargando, esta = estado.descargando === cual;
    c.hidden = hay;
    $("[data-falta-txt]", c).textContent = tr(texto);
    const b = $("[data-bajar]", c);
    b.disabled = bajando; b.textContent = tr(bajando && !esta ? "Espera a que termine la otra descarga" : esta ? "Descargando…" : fallos[cual] ? "Reintentar" : "Descargar");
    const av = $("[data-avance]", c), barra = $("progress", av);
    av.hidden = !esta;
    if (esta) {
      const a = baja[cual], f = a?.fase;
      if (f === "bajando" && a.total) barra.value = a.hechos / a.total; else barra.removeAttribute("value");
      $("[data-avance-txt]", av).textContent = f === "descomprimiendo" ? tr("Descomprimiendo…") : f === "bajando" ? `${mb(a.hechos)} / ${a.total ? mb(a.total) : megas} MB` : tr("Descargando…");
    }
    const er = $("[data-error]", c); er.hidden = !fallos[cual] || hay; er.textContent = fallos[cual] || "";
  }

  function pintar() {
    const on = estado.encendido, s = $("[data-on]", t), hay = estado.modelos[P.origen], voz = VOCES.find(v => v[0] === P.origen);
    s.classList.toggle("on", on); s.setAttribute("aria-checked", on); s.disabled = ocupado || (!on && !hay);
    pintarCaja($("[data-falta]", t), P.origen, voz[2], P.origen === "ja"
      ? `Para oír japonés hay que bajar una vez su modelo (${voz[2]} MB). Queda en tu PC.`
      : `Para oír inglés hay que bajar una vez su modelo (${voz[2]} MB). Queda en tu PC.`);
    $("[data-borrar]", t).hidden = !hay || on;

    const dob = P.doblar && habla(), d = $("[data-doblar]", t);
    d.classList.toggle("on", dob); d.setAttribute("aria-checked", dob); d.disabled = ocupado || !habla();
    $("[data-nohabla]", t).hidden = habla();
    $("[data-doblaje]", t).hidden = !dob;
    pintarCaja($("[data-falta-voz]", t), "doblaje", 157, "Para doblar hay que bajar una vez la voz de IA (157 MB). Queda en tu PC.");
    if (!dob) $("[data-falta-voz]", t).hidden = true;
    const sub = $("[data-subtitulos]", t); sub.classList.toggle("on", P.subtitulos); sub.setAttribute("aria-checked", P.subtitulos);
    $("[data-probar]", t).disabled = probando || !estado.modelos.doblaje;
    $("[data-borrar-voz]", t).hidden = !estado.modelos.doblaje || on;
    const ram = $("[data-ram]", t);
    ram.hidden = P.origen !== "ja";
    ram.textContent = tr(dob ? "En japonés con doblaje usa cerca de 1,3 GB de RAM mientras escucha." : "En japonés usa cerca de 1 GB de RAM mientras escucha.");
    const p = P.con === "arriba" ? root.configTr() : null;
    $("[data-arriba]", t).hidden = !p;
    $("[data-internet]", t).hidden = !p || ["local", "ollama"].includes(p.tipo);
    $("[data-atajo]", t).textContent = P.atajo.n;
  }

  function irA() {
    root.ir("traducir");
    setTimeout(() => { t.scrollIntoView({ behavior: "smooth", block: "start" }); const s = $("[data-on]", t); (s.disabled ? $("[data-bajar]", t) : s).focus({ preventScroll: true }); }, 250);
  }

  // Cambia la configuración; si está encendido y no se puede con lo nuevo, se vuelve a lo de antes o se apaga.
  async function cambiar(k, v) {
    const antes = P[k]; P[k] = v; delete fallos[P.origen];
    if (estado.encendido) {
      if (k === "origen" && !estado.modelos[v]) await apagar(); else if (!await encender()) P[k] = antes;
      await leerEstado();
    }
    guardar(); pintar();
  }

  async function bajarModelo(idioma) {
    delete fallos[idioma]; delete baja[idioma]; estado.descargando = idioma; pintar();
    try {
      await inv("voces_descargar", { idioma }); root.aviso("Modelo listo.", "var(--ok)");
      await leerEstado();
      // Ya encendido: que empiece a doblar sin tener que apagar.
      if (idioma === "doblaje" && estado.encendido && P.doblar) await encender();
    } catch (e) { fallos[idioma] = String(e); }
    await leerEstado(); pintar();
  }
  async function borrarModelo(idioma) {
    try { await inv("voces_borrar", { idioma }); } catch (e) { mal(e); }
    await leerEstado(); pintar();
  }

  function crear() {
    const op = (l, v) => l.map(([k, n]) => `<option value="${k}" ${k === v ? "selected" : ""}>${n}</option>`).join("");
    const destinos = $$("#trDestino option").map(o => [o.value, o.textContent]);
    t = document.createElement("div"); t.className = "tarjeta"; t.id = "rvTarjeta";
    t.innerHTML = `<h2 id="rvTitulo">Subtítulos y doblaje de las voces</h2>
      <p class="ayuda">REX escucha las voces del juego y pone lo que dicen en español. Todo pasa en tu PC: no se graba ni se envía el sonido.</p>
      <div class="interruptor"><div>Encender<small>Deja REX abierto y usa el atajo dentro del juego para empezar y parar.</small></div><button class="switch" type="button" role="switch" data-on aria-labelledby="rvTitulo"></button></div>
      <div class="rp-campos">
        <label class="campo"><span>Idioma de las voces</span><select class="entrada" data-p="origen">${op(VOCES, P.origen)}</select></label>
        <label class="campo"><span>Traducir al</span><select class="entrada" data-p="destino">${op(destinos, P.destino)}</select></label>
        <label class="campo"><span>Traducir con</span><select class="entrada" data-p="con">${op([["local", "Sin internet (gratis)"], ["arriba", "El traductor que elegí arriba"]], P.con)}</select></label>
        <label class="campo"><span>Subtítulo</span><select class="entrada" data-p="arriba">${op([["no", "Abajo"], ["si", "Arriba"]], P.arriba ? "si" : "no")}</select></label>
      </div>
      <p class="ayuda" data-arriba hidden>Si cambias de traductor arriba, apaga y vuelve a encender.</p>
      <p class="ayuda" data-internet hidden>Ojo: es un traductor de internet. El sonido no sale de tu PC, pero el texto de cada frase sí se envía.</p>
      <div class="rp-falta" data-falta hidden>${caja}</div>
      <div class="interruptor"><div id="rvOrigTxt">Mostrar también el original<small>Lo que se oyó, encima de la traducción.</small></div><button class="switch" type="button" role="switch" data-original aria-labelledby="rvOrigTxt"></button></div>
      <div class="interruptor"><div id="rvDobTxt">Doblar con voz de IA<small>REX dice en español lo que hablan los personajes y baja el juego mientras habla.</small></div><button class="switch" type="button" role="switch" data-doblar aria-labelledby="rvDobTxt"></button></div>
      <p class="ayuda" data-nohabla hidden>La voz de IA no habla el idioma elegido en «Traducir al», así que no puede doblar.</p>
      <div data-doblaje hidden>
        <div class="rp-falta" data-falta-voz hidden>${caja}</div>
        <div class="rp-campos">
          <label class="campo"><span>Voz</span><select class="entrada" data-p="voz">${op(VOZ, P.voz)}</select></label>
          <label class="campo"><span>Volumen del juego mientras habla</span><span class="rv-rango"><input type="range" min="5" max="100" step="5" value="${+P.juego || 30}" data-juego><output data-juego-n data-no-traducir>${+P.juego || 30} %</output></span></label>
        </div>
        <div class="interruptor"><div id="rvSubTxt">Mostrar también los subtítulos</div><button class="switch" type="button" role="switch" data-subtitulos aria-labelledby="rvSubTxt"></button></div>
        <div class="rv-botones"><button class="boton sec" type="button" data-probar>Probar voz</button>
          <button class="boton sec" type="button" data-repartir>Repartir las voces otra vez</button></div>
        <p class="ayuda">Cada personaje se queda con su voz y REX la recuerda en cada juego.</p>
        <p class="ayuda">La voz llega uno o dos segundos después de la original.</p>
        <button class="rv-borrar" type="button" data-borrar-voz hidden>Borrar la voz de IA del PC</button>
      </div>
      <div class="rp-atajos"><div class="interruptor"><div>Empezar o parar<small>Púlsalo con el juego delante.</small></div><kbd data-atajo data-no-traducir></kbd><button class="boton sec mini" type="button" data-cambiar>Cambiar</button></div></div>
      <p class="ayuda" data-ram hidden>En japonés usa cerca de 1 GB de RAM mientras escucha.</p>
      <p class="ayuda">La música con letra también puede salir, y las voces muy bajas o encimadas pueden fallar. El juego debe estar en ventana o en pantalla completa sin bordes.</p>
      <button class="rv-borrar" type="button" data-borrar hidden>Borrar del PC</button>`;
    const rp = document.getElementById("rpTarjeta");
    if (rp) rp.after(t); else pag.append(t);

    const orig = $("[data-original]", t), marcar = () => { orig.classList.toggle("on", P.original); orig.setAttribute("aria-checked", P.original); };
    marcar();
    orig.onclick = async () => { await cambiar("original", !P.original); marcar(); };
    $("[data-on]", t).onclick = async () => {
      ocupado = true; pintar();
      if (estado.encendido) await apagar(); else await encender();
      await leerEstado(); ocupado = false; pintar();
    };
    $("[data-doblar]", t).onclick = () => cambiar("doblar", !P.doblar);
    $("[data-subtitulos]", t).onclick = () => cambiar("subtitulos", !P.subtitulos);
    $("[data-juego]", t).oninput = e => { $("[data-juego-n]", t).textContent = `${e.target.value} %`; };
    $("[data-juego]", t).onchange = e => cambiar("juego", +e.target.value);
    $("[data-repartir]", t).onclick = async () => {
      try { await inv("voces_repartir"); root.aviso("Listo: las voces se repartirán de nuevo.", "var(--ok)"); } catch (e) { mal(e); }
    };
    $("[data-probar]", t).onclick = async () => {
      probando = true; pintar();
      try { await inv("voces_probar", { voz: P.voz, destino: P.destino }); } catch (e) { mal(e); }
      probando = false; pintar();
    };
    $$("[data-p]", t).forEach(s => s.onchange = async () => {
      const k = s.dataset.p;
      await cambiar(k, k === "arriba" ? s.value === "si" : s.value);
      s.value = k === "arriba" ? (P.arriba ? "si" : "no") : P[k];
    });
    $("[data-falta] [data-bajar]", t).onclick = () => bajarModelo(P.origen);
    $("[data-falta-voz] [data-bajar]", t).onclick = () => bajarModelo("doblaje");
    $("[data-borrar]", t).onclick = () => borrarModelo(P.origen);
    $("[data-borrar-voz]", t).onclick = () => borrarModelo("doblaje");
    $("[data-cambiar]", t).onclick = async e => {
      const b = e.currentTarget;
      if (b.classList.contains("esperando")) return;
      const nuevo = await root.RexPantalla.capturarAtajo(b);
      if (nuevo) await cambiar("atajo", nuevo);
    };
    pintar();
  }

  const css = document.createElement("style");
  css.textContent = `#rvTarjeta{margin-top:18px}#rvTarjeta button:focus-visible,#rvTarjeta select:focus-visible{outline:2px solid var(--accent);outline-offset:2px}
    .rv-avance{display:flex;align-items:center;gap:10px;margin-top:10px}.rv-avance progress{flex:1;height:8px;accent-color:var(--accent)}
    .rv-botones{display:flex;flex-wrap:wrap;gap:10px;margin:14px 0 10px}.rv-rango{display:flex;align-items:center;gap:10px;min-height:42px}.rv-rango input{flex:1;min-width:0}
    .rv-error{color:var(--bad);margin:10px 0 0}.rv-borrar{background:none;border:0;padding:0;color:inherit;opacity:.65;text-decoration:underline;cursor:pointer;font:inherit;font-size:13px}`;
  document.head.append(css);

  root.__TAURI__.event?.listen("voces-aviso", e => root.aviso(tr(String(e.payload)), "var(--warn)"));
  root.__TAURI__.event?.listen("voces-descarga", e => {
    const a = e.payload;
    if (!t) return;
    baja[a.idioma] = a;
    if (a.fase === "bajando" || a.fase === "descomprimiendo") { estado.descargando = a.idioma; pintar(); }
    else leerEstado().then(pintar);
  });
  // Primero la tarjeta de la pantalla, así esta queda debajo.
  Promise.resolve(root.RexPantalla?.listo).then(leerEstado).then(e => {
    if (!e?.disponible) return;
    crear();
    // eslint-disable-next-line no-undef
    if (typeof COMANDOS !== "undefined") COMANDOS.push(["Subtítulos y doblaje de las voces", irA]);
  });
  root.RexVoces = { abrir: irA };
})(window);
