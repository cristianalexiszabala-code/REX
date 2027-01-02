// REX · Copyright (C) 2026 CAZU · Licencia GPL-3.0-or-later (ver LICENSE).
// Traducir lo que sale en pantalla: tarjeta en «Traducir» para encenderlo y cambiar sus atajos.
// Lo pesado está en src-tauri/src/pantalla.rs y rex-pantalla/. Nunca se enciende solo al abrir REX.
(function (root) {
  "use strict";
  const pag = document.getElementById("pag-traducir");
  if (!pag || !root.__TAURI__) return;
  const S = root.RexSala, { $, $$, esc, tr, inv } = S.u, mal = e => root.aviso(String(e), "var(--bad)");
  const IDIOMAS = [["en", "Inglés", "inglés"], ["ja", "Japonés", "japonés"], ["zh", "Chino", "chino"], ["ko", "Coreano", "coreano"], ["ru", "Ruso", "ruso"], ["fr", "Francés", "francés"], ["de", "Alemán", "alemán"], ["pt", "Portugués", "portugués"], ["it", "Italiano", "italiano"], ["es", "Español", "español"]];
  const ATAJOS = [
    ["ahora", "Traducir ahora", "Traduce lo que se ve. Púlsalo otra vez para quitarlo.", 84],
    ["auto", "Automático", "Traduce solo cada texto nuevo. Púlsalo otra vez para apagarlo.", 89],
    ["zona", "Elegir zona", "Marca con el ratón dónde sale el texto de este juego.", 90],
  ];
  const trPref = () => { try { return JSON.parse(localStorage.getItem("rex-trad")) || {}; } catch (e) { return {}; } };
  const P = Object.assign({ origen: trPref().origen || "en", destino: trPref().destino || "es", con: "local" }, (() => { try { return JSON.parse(localStorage.getItem("rex-pantalla")) || {}; } catch (e) { return {}; } })());
  P.atajos = Object.assign(Object.fromEntries(ATAJOS.map(([k, , , c]) => [k, { ctrl: false, alt: true, shift: false, c, n: "Alt+" + String.fromCharCode(c) }])), P.atajos);
  const guardar = () => localStorage.setItem("rex-pantalla", JSON.stringify(P));
  let estado = null, t = null, ocupado = false, instalando = false;

  function proveedor() {
    if (P.con === "local") return { tipo: "local", url: "", modelo: "", lote: 64 };
    return root.faltaClave() ? null : root.configTr();
  }
  async function encender() {
    const p = proveedor(); if (!p) return false;
    if (!estado.lectores.includes(P.origen)) { root.aviso("Primero instala el lector de ese idioma.", "var(--warn)"); return false; }
    try { await inv("pantalla_encender", { cfg: { proveedor: p, origen: P.origen, destino: P.destino, atajos: P.atajos } }); return true; }
    catch (e) { mal(e); return false; }
  }
  async function apagar() { try { await inv("pantalla_apagar"); } catch (e) { mal(e); } }
  async function leerEstado() { try { estado = await inv("pantalla_estado"); } catch (e) { estado = null; } return estado; }

  function pintar() {
    const on = estado.encendido, s = $("[data-on]", t);
    s.classList.toggle("on", on); s.setAttribute("aria-checked", on); s.disabled = ocupado;
    const falta = !estado.lectores.includes(P.origen), i = IDIOMAS.find(x => x[0] === P.origen);
    $("[data-falta]", t).hidden = !falta;
    $("[data-falta-txt]", t).textContent = tr(`A tu Windows le falta leer ${i ? i[2] : P.origen}. Se instala gratis de Microsoft y pide permiso de administrador.`);
    const b = $("[data-instalar]", t); b.disabled = instalando; b.textContent = tr(instalando ? "Instalando… puede tardar hasta 15 minutos" : "Instalar");
    const arriba = P.con === "arriba", p = arriba ? root.configTr() : null;
    $("[data-arriba]", t).hidden = !arriba;
    $("[data-pago]", t).hidden = !p || ["local", "ollama", "libre"].includes(p.tipo);
    $$("[data-atajo]", t).forEach(x => { x.textContent = P.atajos[x.dataset.atajo].n; });
  }

  /** Espera las teclas nuevas en un botón «Cambiar» (lo usa también rex-voces.js). Devuelve el atajo o null si se cancela. */
  function capturarAtajo(boton) {
    return new Promise(listo => {
      const fin = v => { removeEventListener("keydown", tecla, true); boton.removeEventListener("blur", cancelar); boton.classList.remove("esperando"); boton.textContent = tr("Cambiar"); listo(v); };
      const cancelar = () => fin(null);
      function tecla(e) {
        if (e.key === "Tab") return fin(null);
        e.preventDefault(); e.stopPropagation();
        if (["Control", "Shift", "Alt", "AltGraph", "Meta"].includes(e.key)) return;
        if (e.key === "Escape") return fin(null);
        if (!e.ctrlKey && !e.altKey && !/^F\d+$/.test(e.key)) return root.aviso("Usa Ctrl o Alt con una tecla, o una tecla F.", "var(--warn)");
        const n = root.RexEscritorio.combo(e).replace(/ $/, "Espacio");
        fin({ ctrl: e.ctrlKey, alt: e.altKey, shift: e.shiftKey, c: e.keyCode, n });
      }
      boton.classList.add("esperando"); boton.textContent = tr("Pulsa las teclas… (Esc cancela)");
      addEventListener("keydown", tecla, true); boton.addEventListener("blur", cancelar);
    });
  }
  async function capturar(boton, k) {
    const nuevo = await capturarAtajo(boton);
    if (!nuevo) return;
    const antes = P.atajos[k];
    if (ATAJOS.some(([o]) => o !== k && P.atajos[o].n === nuevo.n)) return root.aviso("Ese atajo ya lo usa otra acción de la pantalla.", "var(--warn)");
    P.atajos[k] = nuevo;
    if (estado.encendido && !await encender()) P.atajos[k] = antes;
    guardar(); pintar();
  }

  function irA() {
    root.ir("traducir");
    setTimeout(() => { t.scrollIntoView({ behavior: "smooth", block: "start" }); $("[data-on]", t).focus({ preventScroll: true }); }, 250);
  }

  function crear() {
    const op = (l, v) => l.map(([k, n]) => `<option value="${k}" ${k === v ? "selected" : ""}>${n}</option>`).join("");
    const destinos = $$("#trDestino option").map(o => [o.value, o.textContent]);
    t = document.createElement("div"); t.className = "tarjeta"; t.id = "rpTarjeta";
    t.innerHTML = `<h2 id="rpTitulo">Traducir lo que sale en pantalla</h2>
      <p class="ayuda">Sirve para casi cualquier juego, aunque REX no conozca su motor. REX lee la pantalla y pone la traducción encima. No cambia el juego.</p>
      <div class="interruptor"><div id="rpOnTxt">Encender<small>Deja REX abierto y usa los atajos dentro del juego.</small></div><button class="switch" type="button" role="switch" data-on aria-labelledby="rpTitulo"></button></div>
      <div class="rp-campos">
        <label class="campo"><span>Idioma del juego</span><select class="entrada" data-p="origen">${op(IDIOMAS, P.origen)}</select></label>
        <label class="campo"><span>Traducir al</span><select class="entrada" data-p="destino">${op(destinos, P.destino)}</select></label>
        <label class="campo"><span>Traducir con</span><select class="entrada" data-p="con">${op([["local", "Sin internet (gratis)"], ["arriba", "El traductor que elegí arriba"]], P.con)}</select></label>
      </div>
      <p class="ayuda" data-arriba hidden>Si cambias de traductor arriba, apaga y vuelve a encender.</p>
      <p class="ayuda" data-pago hidden>Ojo: es un traductor de internet. En automático pide cada texto nuevo y gasta más.</p>
      <div class="rp-falta" data-falta hidden><p data-falta-txt aria-live="polite"></p><button class="boton sec" type="button" data-instalar></button></div>
      <div class="rp-atajos">${ATAJOS.map(([k, n, d]) => `<div class="interruptor"><div>${n}<small>${d}</small></div><kbd data-atajo="${k}" data-no-traducir></kbd><button class="boton sec mini" type="button" data-cambiar="${k}" aria-label="${esc(tr("Cambiar") + ": " + tr(n))}">Cambiar</button></div>`).join("")}</div>
      <p class="ayuda">El juego debe estar en ventana o en pantalla completa sin bordes.</p>
      <p class="ayuda">REX solo mira la pantalla: no entra al juego. Aun así, en juegos en línea revisa sus reglas.</p>`;
    pag.append(t);

    $("[data-on]", t).onclick = async () => {
      ocupado = true; pintar();
      if (estado.encendido) await apagar(); else await encender();
      await leerEstado(); ocupado = false; pintar();
    };
    $$("[data-p]", t).forEach(s => s.onchange = async () => {
      const antes = P[s.dataset.p]; P[s.dataset.p] = s.value;
      if (estado.encendido && !await encender()) {
        // Sin lector o sin clave no se puede seguir con lo nuevo: se apaga y se ve qué falta.
        if (s.dataset.p === "origen" && !estado.lectores.includes(P.origen)) await apagar(); else { P[s.dataset.p] = antes; s.value = antes; }
        await leerEstado();
      }
      guardar(); pintar();
    });
    $("[data-instalar]", t).onclick = async () => {
      instalando = true; pintar();
      try { await inv("pantalla_instalar_idioma", { idioma: P.origen }); await leerEstado(); if (estado.lectores.includes(P.origen)) root.aviso("Lector instalado.", "var(--ok)"); else root.aviso("Windows aún no lo muestra. Reinicia REX o el PC.", "var(--warn)"); }
      catch (e) { mal(e); }
      instalando = false; pintar();
    };
    $$("[data-cambiar]", t).forEach(b => b.onclick = () => { if (!b.classList.contains("esperando")) capturar(b, b.dataset.cambiar); });
    pintar();
  }

  const css = document.createElement("style");
  css.textContent = `#rpTarjeta{margin-top:18px}.rp-campos{display:grid;grid-template-columns:repeat(auto-fit,minmax(250px,1fr));gap:0 12px;margin-top:14px}
    .rp-atajos{margin-bottom:12px}.rp-atajos .interruptor{gap:12px}.rp-atajos .interruptor>div{flex:1}.rp-atajos .boton.mini{margin-left:0}
    .rp-atajos kbd{font:600 13px "Segoe UI",system-ui,sans-serif;border:1px solid var(--line);border-radius:8px;padding:4px 10px;white-space:nowrap}
    .rp-falta{border:1px solid var(--warn);border-radius:12px;padding:12px 14px;margin-bottom:12px}.rp-falta p{margin:0 0 10px}
    #rpTarjeta button:focus-visible,#rpTarjeta select:focus-visible{outline:2px solid var(--accent);outline-offset:2px}`;
  document.head.append(css);

  (S.extras = S.extras || []).push(p => {
    if (!t) return;
    const c = document.createElement("div"); c.className = "tarjeta";
    c.innerHTML = `<h2>Traducir la pantalla</h2><p class="ayuda">Si REX no puede traducir este juego, puede leer lo que sale y poner la traducción encima.</p><button class="boton sec" type="button">Abrir</button>`;
    $("button", c).onclick = irA; p.append(c);
  });

  root.__TAURI__.event?.listen("pantalla-aviso", e => root.aviso(tr(String(e.payload)), "var(--warn)"));
  const listo = leerEstado().then(e => {
    if (!e?.disponible) return;
    crear();
    // eslint-disable-next-line no-undef
    if (typeof COMANDOS !== "undefined") COMANDOS.push(["Traducir lo que sale en pantalla", irA]);
  });
  root.RexPantalla = { abrir: irA, capturarAtajo, listo };
})(window);
