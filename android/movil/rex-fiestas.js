// REX · Copyright (C) 2026 CAZU · Licencia GPL-3.0-or-later (ver LICENSE).
// Fiestas del mundo y de cada país: cuál toca, su decoración, su gorro y su regalo. Sirve en el PC y en el celular
// (copia idéntica en android/movil y src-tauri/movil). La Navidad la sigue dibujando rex-navidad.js, que llama a
// antes() y despues() de este módulo: primero se limpia lo que sale y después pinta lo que entra.
// Sumar un país = sumar fichas a FIESTAS. No toca los fondos. Solo anima transform y opacity.
(function (root) {
  "use strict";
  const PC = !!document.querySelector(".lateral");
  let v = {}, pintada = "", conColor = false, vigia = null, sinOyente = true, perfilVisto = "";

  /* ---------- fecha ---------- */
  function hoy() {
    let s = ""; try { s = localStorage.getItem("rex.navidad.fecha") || ""; } catch (e) {}
    return /^\d{4}-\d\d-\d\d$/.test(s) ? new Date(s + "T12:00:00") : new Date();
  }
  const dia = (a, m, d) => new Date(a, m - 1, d, 12), mas = (f, n) => dia(f.getFullYear(), f.getMonth() + 1, f.getDate() + n);
  const fijo = (m1, d1, m2, d2) => a => [dia(a, m1, d1), dia(m2 < m1 ? a + 1 : a, m2, d2)];
  /** Domingo de Pascua (calendario gregoriano). De ahí salen los carnavales. */
  function pascua(a) {
    const g = a % 19, c = Math.floor(a / 100), h = (c - Math.floor(c / 4) - Math.floor((8 * c + 13) / 25) + 19 * g + 15) % 30;
    const i = h - Math.floor(h / 28) * (1 - Math.floor(29 / (h + 1)) * Math.floor((21 - g) / 11)), j = (a + Math.floor(a / 4) + i + 2 - c + Math.floor(c / 4)) % 7, l = i - j;
    const m = 3 + Math.floor((l + 40) / 44); return dia(a, m, l + 28 - 31 * Math.floor(m / 4));
  }
  const carnaval = a => [mas(pascua(a), -50), mas(pascua(a), -47)];
  /** El n-ésimo día de la semana (0 = domingo) de un mes. */
  const enesimo = (a, m, semana, n) => dia(a, m, 1 + (semana - dia(a, m, 1).getDay() + 7) % 7 + (n - 1) * 7);

  /* ---------- dibujos ---------- */
  const url = (w, h, cuerpo) => `url("data:image/svg+xml,${encodeURIComponent(`<svg xmlns="http://www.w3.org/2000/svg" width="${w}" height="${h}" viewBox="0 0 ${w} ${h}">${cuerpo}</svg>`)}")`;
  const figura = cuerpo => `<svg viewBox="0 0 64 80" width="64" height="80">${cuerpo}</svg>`;
  const grad = (id, a, b, x2 = 0, y2 = 1) => `<linearGradient id="${id}" x1="0" y1="0" x2="${x2}" y2="${y2}"><stop offset="0" stop-color="${a}"/><stop offset="1" stop-color="${b}"/></linearGradient>`;
  const halo = (id, col, op = .9) => `<radialGradient id="${id}"><stop offset="0" stop-color="${col}" stop-opacity="${op}"/><stop offset="1" stop-color="${col}" stop-opacity="0"/></radialGradient>`;
  const sombra = `<ellipse cx="32" cy="77" rx="24" ry="3" fill="#000" opacity=".28"/>`;
  const estrella = (x, y, r, col, op = 1) => { let p = ""; for (let i = 0; i < 10; i++) { const a = i * Math.PI / 5 - Math.PI / 2, d = i % 2 ? r * .45 : r; p += `${(x + Math.cos(a) * d).toFixed(1)},${(y + Math.sin(a) * d).toFixed(1)} `; } return `<polygon points="${p.trim()}" fill="${col}" opacity="${op}"/>`; };
  const corazon = (x, y, k, col, op = 1) => `<path transform="translate(${x} ${y}) scale(${k})" d="M0 5C-9-1-7-8-3-8C-1-8 0-6 0-5C0-6 1-8 3-8C7-8 9-1 0 5Z" fill="${col}" opacity="${op}"/>`;

  // Guirnalda: cordón y cuatro adornos por mosaico de 160 x 34. base = todos apagados; a y b se turnan el brillo.
  function guirnalda(adorno, luz, cordon = "#4a3a5a") {
    const hilo = `<path d="M0 3Q40 13 80 3Q120 13 160 3" fill="none" stroke="${cordon}" stroke-width="1.6"/>`;
    const brillo = cuales => url(160, 34, cuales.map(i => halo("g" + i, luz(i)) + `<circle cx="${20 + i * 40}" cy="18" r="15" fill="url(#g${i})" opacity=".75"/>${adorno(i)}`).join(""));
    return [url(160, 34, hilo + [0, 1, 2, 3].map(i => `<g opacity=".85">${adorno(i)}</g>`).join("")), brillo([0, 2]), brillo([1, 3])];
  }
  // Banderín colgado del cordón en x = 20 + i*40.
  const banderin = (i, franjas, extra = "") => { const x = 20 + i * 40, y = 8; return franjas.map((c, k) => { const n = franjas.length, a = y + 20 * k / n, b = y + 20 * (k + 1) / n, an = t => 12 * (1 - (t - y) / 20); return `<path d="M${x - an(a)} ${a}H${x + an(a)}L${x + an(b)} ${b}H${x - an(b)}Z" fill="${c}"/>`; }).join("") + extra + `<path d="M${x - 12} 8H${x + 12}" stroke="#fff" stroke-width="1" opacity=".6"/>`; };

  // Bandera colgante: rectangular, para que se vean todas las franjas (en triángulo la de abajo se pierde).
  const bandera = (i, franjas, extra = "") => { const x = 20 + i * 40, h = 18 / franjas.length; return franjas.map((c, k) => `<rect x="${x - 11}" y="${9 + h * k}" width="22" height="${h + .3}" fill="${c}"/>`).join("") + extra + `<path d="M${x - 12} 8.5H${x + 12}" stroke="#fff" stroke-width="1.2" opacity=".7"/>`; };

  // Cosas repartidas siempre igual (sin azar de verdad), lejos de los bordes para que el mosaico no se note.
  function reparto(lado, n, cosa, op, semilla) {
    let s = semilla; const az = () => (s = (s * 16807) % 2147483647) / 2147483647;
    let c = ""; const col = Math.ceil(Math.sqrt(n)), celda = lado / col;
    for (let i = 0; i < n; i++) { const x = (i % col + .15 + az() * .7) * celda, y = (Math.floor(i / col) + .15 + az() * .7) * celda; c += `<g transform="translate(${x.toFixed(1)} ${y.toFixed(1)}) rotate(${Math.round(az() * 70 - 35)})" opacity="${(op * (.65 + az() * .35)).toFixed(2)}">${cosa(i, az)}</g>`; }
    return url(lado, lado, c);
  }
  const papelito = cols => (i) => i % 4 === 3 ? `<path d="M-6 0q3-5 6 0t6 0" fill="none" stroke="${cols[i % cols.length]}" stroke-width="1.8" stroke-linecap="round"/>` : i % 2 ? `<rect x="-2" y="-4" width="4" height="8" rx="1" fill="${cols[i % cols.length]}"/>` : `<circle r="2.6" fill="${cols[i % cols.length]}"/>`;
  const confeti = cols => [reparto(300, 20, papelito(cols), .8, 4242), reparto(420, 12, papelito(cols), .5, 991)];
  const fuego = cols => `<svg viewBox="-40 -40 80 80" width="100%" height="100%">${Array.from({ length: 14 }, (_, i) => { const a = i * Math.PI / 7, c = cols[i % cols.length], x = Math.cos(a), y = Math.sin(a); return `<path d="M${(x * 10).toFixed(1)} ${(y * 10).toFixed(1)}L${(x * 30).toFixed(1)} ${(y * 30).toFixed(1)}" stroke="${c}" stroke-width="1.8" stroke-linecap="round" opacity=".8"/><circle cx="${(x * 35).toFixed(1)}" cy="${(y * 35).toFixed(1)}" r="2" fill="${c}"/>`; }).join("")}<circle r="4" fill="#fff" opacity=".8"/></svg>`;

  /* ---------- gorros (pixeles, como los de rex-companero.js) ---------- */
  // Cifras de 3 x 5 para el año del gorro de gala.
  const DIGITOS = ["ooo o.o o.o o.o ooo", ".o. oo. .o. .o. ooo", "ooo ..o ooo o.. ooo", "ooo ..o ooo ..o ooo", "o.o o.o ooo ..o ..o", "ooo o.. ooo ..o ooo", "ooo o.. ooo o.o ooo", "ooo ..o ..o .o. .o.", "ooo o.o ooo o.o ooo", "ooo o.o ooo ..o ooo"].map(d => d.split(" "));
  const gala = a => { const [x, y] = [Math.floor(a / 10) % 10, a % 10].map(n => DIGITOS[n]), k = t => t.replace(/\./g, "k"); return [...["kkkkkkkkkkk", ...x.map((t, i) => `kk${k(t)}k${k(y[i])}kk`), "yyyyyyyyyyy", "kkkkkkkkkkk"].map(t => `.${t}.`), "kkkkkkkkkkkkk"]; };
  const GORROS = {
    gala: ["Gala de Año Nuevo", 0, gala(27), { k: "#2b2650", o: "#ffd23d", y: "#e8b023" }],
    vela: ["Velita", 0, ["....y....", "...yoy...", "...ooo...", "....k....", "..wwwww..", "..wwwww..", "..wwwgw..", "bbbbbbbbb"], { y: "#fff3a0", o: "#ff9a2e", k: "#3a2a20", w: "#ffe9c9", g: "#e8c89a", b: "#d9a441" }],
    marimonda: ["Marimonda", 0, ["gg.......gg", "gyg.....gyg", "gyg.rrr.gyg", "ggrrrrrrrgg", ".rwkrrrkwr.", "..rrrrrrr..", "....ryr....", "....ryr....", ".....r....."], { g: "#1fa855", y: "#ffd23d", r: "#e5383b", w: "#ffffff", k: "#241a33" }],
    vueltiao: ["Sombrero vueltiao", 0, ["...ckckc...", "...kckck...", "..ckckckc..", "..yyyyyyy..", "..bbbbbbb..", "..rrrrrrr..", "ccccccccccc", "kckckckckck", ".ccccccccc."], { c: "#e8d5a8", k: "#2b2420", y: "#fcd116", b: "#1c4fb8", r: "#ce1126" }],
    corazones: ["Diadema de corazones", 0, [".rr.rr.....", ".rrrrr.....", "..rrr..pp.p", "...r...ppppp", "...k....pp.", "...k.....k.", "..kkkkkkkk.", ".kk.....kk."], { r: "#ff4d6d", p: "#ff9ecb", k: "#a83a6e" }],
  };

  /* ---------- las fichas ---------- */
  // colores: accent con letra «on» en el PC; en el celular el botón se degrada y lleva letra oscura (accentM).
  const F = (id, nombre, emoji, paises, dias, saludo, accent, accent2, on, accentM = accent) => ({ id, nombre, emoji, paises, dias, saludo, colores: { accent, accent2, on, accentM } });
  const FIESTAS = [
    Object.assign(F("navidad", "Navidad", "🎄", null, fijo(12, 1, 1, 6), "", "#d62f33", "#ffc94d", "#ffffff"), { gorro: "papa", regalo: { objetos: [], caja: "rara" } }),
    Object.assign(F("anio", "Año Nuevo", "🎆", null, fijo(12, 30, 1, 2), d => d.getMonth() === 11 && d.getDate() === 30 ? "¡Ya casi es Año Nuevo!" : "¡Feliz Año Nuevo!", "#e2ac27", "#d5ddff", "#0b0714"), {
      gorro: "gala", regalo: { objetos: ["g.gala", "relojnoche"], caja: "rara" }, fuegos: ["#ffd23d", "#e8eeff", "#ff8ac4"], caen: () => confeti(["#ffd23d", "#dfe6ff", "#e2ac27", "#ff8ac4"]),
      guirnalda: () => guirnalda(i => i % 2 ? estrella(20 + i * 40, 18, 9, "#e8eeff") + estrella(20 + i * 40, 18, 4, "#fff") : banderin(i, ["#ffd86b", "#c9961a"], estrella(20 + i * 40, 15, 4, "#fff")), i => i % 2 ? "#cfd8ff" : "#ffd23d", "#8a7a3a"),
      figura: () => figura(`<defs>${grad("rxa-o", "#ffe08a", "#a8761a")}${grad("rxa-c", "#fffdf2", "#e6dcc0")}${grad("rxa-v", "#fff6c2", "#f0b429")}</defs>${sombra}<circle cx="32" cy="29" r="23" fill="url(#rxa-o)"/><circle cx="32" cy="29" r="19" fill="url(#rxa-c)"/><path d="M32 12v4M32 42v4M15 29h4M45 29h4M23.5 14.3l2 3.4M40.5 14.3l-2 3.4M17.3 20.5l3.4 2M46.7 20.5l-3.4 2M17.3 37.5l3.4-2M46.7 37.5l-3.4-2" stroke="#6b5420" stroke-width="1.6" stroke-linecap="round"/><path d="M32 29V15" stroke="#241a33" stroke-width="2" stroke-linecap="round"/><path d="M32 29V19" stroke="#c0392b" stroke-width="3" stroke-linecap="round"/><circle cx="32" cy="29" r="2.2" fill="#241a33"/><circle cx="32" cy="4.5" r="3" fill="url(#rxa-o)"/>` +
        [[18, -14, 1], [46, 14, -1]].map(([x, g]) => `<g transform="translate(${x} 62) rotate(${g})"><path d="M-7-12H7L2 2H-2Z" fill="url(#rxa-v)"/><path d="M-7-12H7L6-9H-6Z" fill="#fff" opacity=".7"/><path d="M0 2V13" stroke="#cfd8ff" stroke-width="2"/><ellipse cx="0" cy="14" rx="6" ry="1.8" fill="#cfd8ff"/><circle cx="-1" cy="-7" r="1" fill="#fff"/><circle cx="2" cy="-4" r=".8" fill="#fff"/></g>`).join("") + `<g class="rxf-a">${estrella(32, 55, 4, "#fff3b0")}${estrella(6, 40, 3, "#ffd23d")}</g><g class="rxf-b">${estrella(59, 40, 3.4, "#fff")}${estrella(32, 68, 2.6, "#ffd23d")}</g>`),
    }),
    Object.assign(F("velitas", "Velitas", "🕯️", ["CO"], fijo(12, 7, 12, 8), "¡Feliz Día de las Velitas!", "#f0a020", "#7fb2ff", "#0b0714"), {
      gorro: "vela", regalo: { objetos: ["g.vela", "farolito"], caja: "comun" }, sube: true,
      caen: () => { const luz = (i, az) => { const r = 4 + az() * 4; return halo("l", "#ffb347", .95) + `<circle r="${(r * 1.8).toFixed(1)}" fill="url(#l)"/><circle r="${(r * .35).toFixed(1)}" fill="#fff3c4"/>`; }; return [reparto(300, 12, luz, .75, 77), reparto(420, 8, luz, .5, 303)]; },
      guirnalda: () => { const C = [["#ff5c6c", "#b3242f"], ["#ffd166", "#c98a10"], ["#4cc9f0", "#1b6f9a"], ["#7ee787", "#2c8a45"]]; return guirnalda(i => { const x = 20 + i * 40, [a, b] = C[i]; return grad("f" + i, a, b) + `<path d="M${x} 7v4" stroke="#4a3a5a"/><path d="M${x - 6} 11H${x + 6}L${x + 10} 16V25L${x + 6} 30H${x - 6}L${x - 10} 25V16Z" fill="url(#f${i})"/><path d="M${x - 4} 11L${x - 6} 20.5L${x - 4} 30M${x + 4} 11L${x + 6} 20.5L${x + 4} 30" fill="none" stroke="#fff" stroke-width=".7" opacity=".45"/><ellipse cx="${x}" cy="21" rx="3" ry="5" fill="#fff3c4" opacity=".8"/><rect x="${x - 5}" y="9.5" width="10" height="2.5" rx="1" fill="#7a5a2a"/><rect x="${x - 5}" y="29" width="10" height="2.5" rx="1" fill="#7a5a2a"/>`; }, i => C[i][0]); },
      figura: () => { const vela = (x, y, h, col, k) => `<rect x="${x - 3}" y="${y - h}" width="6" height="${h}" rx="1.4" fill="${col}"/><rect x="${x - 3}" y="${y - h}" width="2" height="${h}" fill="#fff" opacity=".3"/><g class="rxf-${k}"><circle cx="${x}" cy="${y - h - 4}" r="8" fill="url(#rxv-h)"/></g><path d="M${x} ${y - h - 10}C${x + 4} ${y - h - 4} ${x + 3} ${y - h} ${x} ${y - h}C${x - 3} ${y - h} ${x - 4} ${y - h - 4} ${x} ${y - h - 10}Z" fill="#ff9a2e"/><ellipse cx="${x}" cy="${y - h - 2.6}" rx="1.4" ry="2.6" fill="#fff3a0"/>`;
        return figura(`<defs>${grad("rxv-p", "#ffcf6b", "#e0662e")}${halo("rxv-h", "#ffc15a", .8)}${halo("rxv-i", "#ffd98a", .95)}</defs>${sombra}<circle cx="32" cy="27" r="27" fill="url(#rxv-h)"/><path d="M32 1v8" stroke="#8a6a3a" stroke-width="1.6"/><path d="M21 12H43L50 22V36L43 46H21L14 36V22Z" fill="url(#rxv-p)"/><ellipse cx="32" cy="29" rx="12" ry="15" fill="url(#rxv-i)"/><path d="M26 12L22 29L26 46M38 12L42 29L38 46" fill="none" stroke="#a84a1c" stroke-width="1" opacity=".6"/><rect x="28.5" y="24" width="7" height="14" rx="1.4" fill="#fff6e0"/><path d="M32 14C36 19 35 24 32 24C29 24 28 19 32 14Z" fill="#ff8a1f"/><ellipse cx="32" cy="21.5" rx="1.5" ry="2.8" fill="#fff3a0"/><rect x="19" y="8" width="26" height="5" rx="2" fill="#7a4a26"/><rect x="19" y="45" width="26" height="5" rx="2" fill="#7a4a26"/><path d="M32 50v6M29 56h6" stroke="#e8b023" stroke-width="1.6"/>` + vela(10, 76, 12, "#e5484d", "a") + vela(22, 77, 8, "#4aa8ff", "b") + vela(43, 77, 9, "#3ddc84", "a") + vela(55, 76, 13, "#fff0d0", "b")); },
    }),
    Object.assign(F("barranquilla", "Carnaval de Barranquilla", "🎭", ["CO"], carnaval, "¡Quien lo vive es quien lo goza!", "#ffcf00", "#3ddc84", "#0b0714"), {
      gorro: "marimonda", regalo: { objetos: ["g.marimonda", "mascara"], caja: "comun" }, caen: () => confeti(["#ffd23d", "#2fbf6a", "#ff4b55", "#4aa8ff", "#ff6fcf"]),
      guirnalda: () => guirnalda(i => banderin(i, [["#1fa855"], ["#ffd23d"], ["#e5383b"], ["#ffd23d"]][i], `<circle cx="${20 + i * 40}" cy="14" r="2.6" fill="#fff"/>`), i => ["#1fa855", "#ffd23d", "#e5383b", "#ffd23d"][i], "#7a5a2a"),
      figura: () => figura(`<defs>${grad("rxb-r", "#ff5a4d", "#b3161f")}${grad("rxb-n", "#ffd23d", "#e58a10")}</defs>${sombra}<g fill="#1fa855"><circle cx="11" cy="28" r="11"/><circle cx="53" cy="28" r="11"/></g><g fill="#ffd23d"><circle cx="11" cy="28" r="6.5"/><circle cx="53" cy="28" r="6.5"/></g><g fill="#e5383b"><circle cx="11" cy="28" r="2.5"/><circle cx="53" cy="28" r="2.5"/></g><path d="M32 6C47 6 52 18 50 34C48 50 40 58 32 58S16 50 14 34C12 18 17 6 32 6Z" fill="url(#rxb-r)"/><path d="M18 14C22 10 27 8 32 8s10 2 14 6" fill="none" stroke="#ffd23d" stroke-width="2.4" stroke-dasharray="3 3"/><g fill="#fff" stroke="#2f6fe0" stroke-width="2.4"><circle cx="23" cy="27" r="6.4"/><circle cx="41" cy="27" r="6.4"/></g><g fill="#1a1226"><circle cx="24" cy="28" r="2.8"/><circle cx="40" cy="28" r="2.8"/></g><path d="M20 47C25 54 39 54 44 47C38 50 26 50 20 47Z" fill="#fff" stroke="#ffd23d" stroke-width="1.6"/><path d="M28 31C27 46 24 60 30 68C34 73 40 70 39 65C38 62 35 64 34 62C33 52 37 42 36 31C34 28 30 28 28 31Z" fill="url(#rxb-n)"/><path d="M28 40h8M27 49h7M27 58h7" stroke="#1fa855" stroke-width="2.6"/>`),
    }),
    Object.assign(F("indep-co", "20 de julio", "🇨🇴", ["CO"], fijo(7, 17, 7, 20), "¡Viva Colombia!", "#fcd116", "#6b9bff", "#0b0714"), {
      gorro: "vueltiao", regalo: { objetos: ["g.vueltiao", "bandera-co"], caja: "comun" }, caen: () => confeti(["#fcd116", "#fcd116", "#2f66d6", "#e0203a"]),
      guirnalda: () => guirnalda(i => bandera(i, ["#fcd116", "#fcd116", "#1c4fb8", "#ce1126"]), i => "#ffe27a", "#8a7a3a"),
      figura: () => { const paja = "M32 16C43 16 46 26 47 46C38 50 26 50 17 46C18 26 21 16 32 16Z";
        return figura(`<defs>${grad("rxs-p", "#f7e8c0", "#d3b47a")}<clipPath id="rxs-k"><path d="${paja}"/></clipPath></defs>${sombra}<ellipse cx="32" cy="50" rx="31" ry="13" fill="url(#rxs-p)"/><ellipse cx="32" cy="50" rx="27" ry="10.5" fill="none" stroke="#2b2420" stroke-width="3" stroke-dasharray="3 2.4"/><ellipse cx="32" cy="48.5" rx="21" ry="7.6" fill="none" stroke="#2b2420" stroke-width="1.6"/><path d="${paja}" fill="url(#rxs-p)"/><g clip-path="url(#rxs-k)" fill="none" stroke="#2b2420"><path d="M10 22Q32 27 54 22" stroke-width="3" stroke-dasharray="3 2"/><path d="M10 29Q32 34 54 29" stroke-width="1.4"/><path d="M10 35Q32 41 54 35" stroke="#fcd116" stroke-width="4"/><path d="M10 39Q32 45 54 39" stroke="#1c4fb8" stroke-width="3"/><path d="M10 42Q32 48 54 42" stroke="#ce1126" stroke-width="3"/></g><path d="M32 16v10M24 18q2 4 4 8M40 18q-2 4-4 8" stroke="#2b2420" stroke-width="1" fill="none"/><g class="rxf-a">${estrella(8, 22, 4, "#fcd116")}</g><g class="rxf-b">${estrella(56, 16, 3.4, "#fff")}</g>`); },
    }),
    Object.assign(F("amor-co", "Amor y Amistad", "💝", ["CO"], a => { const s = enesimo(a, 9, 6, 3); return [mas(s, -5), mas(s, 1)]; }, "¡Feliz Amor y Amistad!", "#c2266a", "#ff9ecb", "#ffffff", "#ff6fa8"), {
      gorro: "corazones", regalo: { objetos: ["g.corazones"], caja: "comun" }, sube: true,
      caen: () => { const c = (i, az) => corazon(0, 0, +(.8 + az() * .8).toFixed(2), ["#ff4d6d", "#ff9ecb", "#d63a7a"][i % 3]); return [reparto(300, 14, c, .6, 55), reparto(420, 9, c, .4, 808)]; },
      guirnalda: () => guirnalda(i => { const x = 20 + i * 40; return i % 2 ? `<path d="M${x} 8v4" stroke="#a83a6e"/><rect x="${x - 10}" y="12" width="20" height="14" rx="2" fill="#fff3f6"/><path d="M${x - 10} 13L${x} 21L${x + 10} 13" fill="none" stroke="#d68aa5" stroke-width="1.2"/>` + corazon(x, 21, .55, "#e0245e") : `<path d="M${x} 8v5" stroke="#a83a6e"/>` + corazon(x, 21, 1.35, "#ff4d6d") + corazon(x - 3, 17, .3, "#fff", .8); }, i => i % 2 ? "#ffd1e0" : "#ff4d6d", "#8a3a5a"),
      figura: () => figura(`<defs>${grad("rxm-c", "#e0457f", "#8f1d49")}${grad("rxm-t", "#ff7aa8", "#c2266a")}</defs>${sombra}<path d="M14 40L22 8l26 6-6 30Z" fill="#fff6ea"/><path d="M24 17l18 4M22 23l18 4M21 29l10 2.4" stroke="#b9a58a" stroke-width="1.4"/>${corazon(37, 34, .9, "#e0245e")}<g><circle cx="16" cy="40" r="6" fill="#ffd166"/><circle cx="26" cy="37" r="6.4" fill="#4cc9f0"/><circle cx="38" cy="38" r="6" fill="#7ee787"/><circle cx="48" cy="41" r="6" fill="#c39bff"/><path d="M5 37l6 3-6 3zM59 39l-6 3 6 3z" fill="#c39bff"/></g><path d="M8 42H56L52 74Q52 76 50 76H14Q12 76 12 74Z" fill="url(#rxm-c)"/><path d="M16 42l3 34M48 42l-3 34" stroke="#ff9ecb" stroke-width="1" opacity=".5"/><rect x="6" y="41" width="52" height="8" rx="3" fill="url(#rxm-t)"/><rect x="28" y="41" width="8" height="35" fill="#ffd86b"/><path d="M32 45C22 34 16 48 32 45C48 48 42 34 32 45Z" fill="#ffd86b" stroke="#c9961a" stroke-width="1"/><g class="rxf-a">${corazon(8, 18, .8, "#ff4d6d")}</g><g class="rxf-b">${corazon(55, 24, .9, "#ff9ecb")}</g>`),
    }),
  ];
  const ficha = id => FIESTAS.find(f => f.id === id) || null;

  /* ---------- cuál toca ---------- */
  const PAISES = [["CO", "Colombia"], ["US", "Estados Unidos"], ["VE", "Venezuela"], ["PE", "Perú"], ["AR", "Argentina"]];
  const ZONAS = [["CO", /^America\/Bogota$/], ["VE", /^America\/Caracas$/], ["PE", /^America\/Lima$/], ["AR", /^America\/(Argentina\/|Buenos_Aires|Cordoba|Mendoza|Catamarca|Jujuy)/],
    ["US", /^(America\/(New_York|Chicago|Denver|Los_Angeles|Phoenix|Anchorage|Detroit|Boise|Juneau|Sitka|Nome|Yakutat|Metlakatla|Menominee|Adak|Indiana\/|Kentucky\/|North_Dakota\/)|Pacific\/Honolulu)/]];
  function paisDe(x) {
    const e = x["fie.pais"] || "perfil";
    if (e === "mundo") return "";
    if (PAISES.some(p => p[0] === e)) return e;
    // El PC sigue al país del perfil (si no lo dijo, no se adivina); el celular no tiene perfil y usa su zona horaria.
    if (PC) return root.RexPremios?.perfil?.()?.pais || "";
    let z = ""; try { z = Intl.DateTimeFormat().resolvedOptions().timeZone || ""; } catch (y) {}
    return ZONAS.find(q => q[1].test(z))?.[0] || "";
  }
  /** Año en que empezó la fiesta si el día d cae dentro; si no, 0. */
  function enDias(f, d) {
    for (const a of [d.getFullYear(), d.getFullYear() - 1]) { const [i, z] = f.dias(a); if (d >= mas(i, 0) && d <= mas(z, 0)) return a; }
    return 0;
  }
  const dura = f => { const [i, z] = f.dias(hoy().getFullYear()); return Math.round((z - i) / 86400000) + 1; };
  /** La que toca por fecha y país: primero las del país; entre varias, la más corta. */
  function porFecha(x) {
    const d = hoy(), p = paisDe(x), van = FIESTAS.filter(f => enDias(f, mas(d, 0)) && !(f.id === "navidad" && x["nav.modo"] === "no") && (!f.paises || f.paises.includes(p)));
    const mias = van.filter(f => f.paises);
    return (mias.length ? mias : van).sort((a, b) => dura(a) - dura(b))[0] || null;
  }
  function cual(x = v) {
    const m = x["fie.modo"] || "auto";
    if (m === "no") return "";
    if (ficha(m)) return m;
    if (x["nav.modo"] === "si") return "navidad";
    return porFecha(x)?.id || "";
  }
  const activa = () => ficha(pintada);
  const saludo = (f = activa()) => !f || !f.saludo ? "" : typeof f.saludo === "function" ? f.saludo(hoy()) : f.saludo;

  /* ---------- regalos (solo PC: el celular no tiene premios) ---------- */
  /** La fiesta que hoy tiene regalo sin abrir. Solo por fecha real: una puesta a mano no regala. */
  function regaloPendiente() {
    if (!PC || (v["fie.modo"] || "auto") === "no") return null;
    const e = root.RexPremios?.estado(); if (!e) return null;
    const f = porFecha(v); if (!f) return null;
    const clave = `${f.id}-${enDias(f, mas(hoy(), 0))}`;
    return e.fiestas?.[clave] ? null : { f, clave };
  }
  /** Cobra el regalo y devuelve lo que salió. Se anota antes de dar nada: dos clics no dan dos. */
  function cobrar() {
    const r = regaloPendiente(); if (!r) return null;
    const P = root.RexPremios, e = P.estado(); e.fiestas = e.fiestas || {}; e.fiestas[r.clave] = Date.now();
    let huellas = r.f.regalo.objetos.length ? 0 : 60; const nuevos = [];
    for (const id of r.f.regalo.objetos) if (e.tengo[id]) huellas += 60; else { e.tengo[id] = Date.now(); nuevos.push(id); }
    P.dar({ huellas, caja: r.f.regalo.caja, callado: true }); P.cambio();
    return { f: r.f, objetos: nuevos, huellas, caja: r.f.regalo.caja };
  }
  const tr = s => (root.RexIdioma?.t ? root.RexIdioma.t(s) : s);
  const el = (tag, clase, texto) => { const e = document.createElement(tag); e.className = clase; if (texto) e.textContent = texto; return e; };
  function abrirRegalo() {
    const x = cobrar(); if (!x) return ponerBoton();
    ponerBoton();
    const velo = el("div", "rxf-velo"), c = el("div", "rxf-ventana"); velo.setAttribute("role", "dialog"); velo.setAttribute("aria-modal", "true"); velo.setAttribute("aria-label", tr("Tu regalo"));
    const antes = document.activeElement, cerrar = () => { removeEventListener("keydown", tecla, true); velo.remove(); antes?.isConnected && antes.focus(); };
    const tecla = ev => { if (ev.key === "Escape") { ev.preventDefault(); ev.stopPropagation(); cerrar(); } else if (ev.key === "Tab") { const l = [...velo.querySelectorAll("button")]; ev.preventDefault(); l[(l.indexOf(document.activeElement) + (ev.shiftKey ? l.length - 1 : 1)) % l.length].focus(); } };
    addEventListener("keydown", tecla, true);
    c.append(el("div", "rxf-paquete", "🎁"), el("h2", "", `${x.f.emoji} ${tr(x.f.nombre)}`));
    const l = el("div", "rxf-premios"), botones = el("div", "rxf-botones");
    // Los dibujos de la casita se cargan la primera vez que se entra: aquí se piden y se ponen cuando llegan.
    const listo = Promise.resolve(root.RexCasita?.cargar?.()).catch(() => {});
    const premio = (dibujar, nombre) => { const d = el("div", "rxf-premio"), i = el("i", ""); d.append(i, el("small", "", nombre)); l.append(d); listo.then(() => { try { const c = dibujar(); if (c) i.append(c); } catch (y) { console.warn("regalo", y); } }); };
    const boton = (texto, hacer, sec) => { const b = el("button", sec ? "boton sec" : "boton", tr(texto)); b.type = "button"; b.onclick = hacer; botones.append(b); };
    for (const id of x.objetos) {
      const o = root.RexPremios.OBJETOS[id];
      premio(() => id.startsWith("g.") ? root.RexCompanero?.dibujoGorro(id.slice(2)) : root.RexCasitaDibujos?.dibujo(id, o.tipo, 3).c, tr(o.nombre));
      if (id.startsWith("g.")) boton("Ponérselo", () => { root.RexCompanero?.ponerGorro(id.slice(2)); cerrar(); });
      else boton("Ver en la casita", () => { cerrar(); root.ir?.("casita"); }, true);
    }
    premio(() => root.RexCasitaDibujos?.lienzo(56, 52, 1.6, g => { g.translate(28, 48); root.RexCasitaDibujos.cajaPremio(x.caja); }), tr(root.RexPremios.CAJAS[x.caja].nombre));
    if (x.huellas) premio(() => el("b", "", "🐾"), `+${x.huellas} ${tr("huellas")}`);
    boton("Listo", cerrar, true);
    c.append(l, botones); velo.append(c); document.body.append(velo); root.RexVivos?.confeti(); root.RexSonidos?.logro?.(); botones.querySelector("button").focus();
  }

  /* ---------- estilo (cuelga de body.rxf) ---------- */
  const st = document.createElement("style");
  st.textContent = `
.rxf-capa,.rxf-cae{pointer-events:none;display:none}
body.rxf .rxf-capa{display:block}
.rxf-luces{height:34px;overflow:hidden}
.rxf-luces i{position:absolute;inset:0;background-repeat:repeat-x;background-position:left top}
.rxf-luces .rxf-0{background-image:var(--rxf-g0)}
.rxf-luces .rxf-a{background-image:var(--rxf-ga)}
.rxf-luces .rxf-b{background-image:var(--rxf-gb)}
.rxf-luces .rxf-a,svg .rxf-a{animation:rxfLuz 1.8s ease-in-out infinite alternate}
.rxf-luces .rxf-b,svg .rxf-b{animation:rxfLuz 1.8s ease-in-out -1.8s infinite alternate}
@keyframes rxfLuz{0%,25%{opacity:.15}75%,100%{opacity:1}}
body.rxf:not(.rxf-sin-cae) .rxf-cae{display:block;position:fixed;inset:0;overflow:hidden}
.rxf-cae>i{position:absolute;left:0;right:0;bottom:0;animation:rxfCae linear infinite;will-change:transform}
.rxf-cae .rxf-1{top:-300px;background-image:var(--rxf-c1);animation-duration:19s;--rxf-t:300px}
.rxf-cae .rxf-2{top:-420px;background-image:var(--rxf-c2);animation-duration:33s;--rxf-t:420px}
.rxf-sube .rxf-cae>i{animation-direction:reverse;animation-duration:34s}
.rxf-sube .rxf-cae .rxf-2{animation-duration:55s}
@keyframes rxfCae{from{transform:translate3d(0,0,0)}to{transform:translate3d(0,var(--rxf-t),0)}}
.rxf-cae b{position:absolute;width:120px;height:120px;opacity:0;animation:rxfFuego 5s ease-out infinite}
.rxf-cae b:nth-of-type(1){left:28%;top:7%}.rxf-cae b:nth-of-type(2){left:58%;top:16%;animation-delay:1.7s}.rxf-cae b:nth-of-type(3){left:82%;top:5%;animation-delay:3.3s}
@keyframes rxfFuego{0%{transform:scale(.15);opacity:0}10%{opacity:.85}45%{opacity:.4}60%,100%{transform:scale(1.1);opacity:0}}
.rxf-saludo{display:none}
body.rxf .rxf-saludo{display:block;margin:6px 0 0;font-weight:800;font-size:16px;color:var(--accent2);text-shadow:0 1px 3px rgba(0,0,0,.55);opacity:1}
body.rxf .rxf-saludo::before{content:attr(data-e) " "}
.rxf-regalo{margin:8px 0 0;display:inline-block}
.rxf-velo{position:fixed;inset:0;z-index:9000;display:grid;place-items:center;background:rgba(8,6,14,.8);padding:16px}
.rxf-ventana{width:min(520px,100%);max-height:calc(100vh - 32px);overflow:auto;text-align:center;padding:22px;border-radius:20px;background:var(--panel-solid,#1b1230);border:2px solid var(--accent2,#ffc94d);color:var(--text,#f3eefe)}
.rxf-ventana h2{margin:6px 0 14px;display:block;text-align:center}
.rxf-paquete{font-size:56px;line-height:1.1;animation:rxfAbre .7s cubic-bezier(.3,1.6,.5,1) both}
@keyframes rxfAbre{from{transform:scale(.3) rotate(-18deg);opacity:0}}
.rxf-premios{display:flex;flex-wrap:wrap;gap:12px;justify-content:center}
.rxf-premio{display:grid;gap:6px;justify-items:center;min-width:100px;padding:10px;border-radius:14px;background:rgba(255,255,255,.07)}
.rxf-premio i{display:grid;place-items:center;height:72px;font-style:normal;font-size:40px}
.rxf-premio canvas{max-width:96px;max-height:72px;min-width:48px;object-fit:contain;image-rendering:pixelated}
.rxf-botones{display:flex;flex-wrap:wrap;gap:8px;justify-content:center;margin-top:16px}
body.rxn-quieta :is(.rxf-capa,.rxf-cae) *{animation-play-state:paused!important}
body.rxf.rxf-quietas :is(.rxf-luces i,.rxf-figura g){animation:none!important;opacity:1}
html:is([data-rx-mov="no"],[data-rx-anim="no"]) :is(body.rxf :is(.rxf-capa,.rxf-cae) *,.rxf-paquete){animation:none!important}
html[data-rx-calidad="baja"] body.rxf .rxf-cae{display:none}
@media (prefers-reduced-motion:reduce){html:not([data-rx-mov="todo"]) :is(body.rxf :is(.rxf-capa,.rxf-cae) *,.rxf-paquete){animation:none!important}}
` + (PC ? `
.rxf-luces{position:fixed;left:0;right:0;top:0;z-index:2}
.rxf-cae{z-index:0}
body.rxf .app :is(.lateral,.principal){padding-top:30px}
body.rxf .app .principal .barra-sup{padding-top:6px}
body.rxf .nav-hueco{position:relative;min-height:0;container-type:size}
.rxf-figura{position:absolute;left:50%;bottom:6px;margin-left:-32px;line-height:0}
@container (max-height:92px){.rxf-figura{visibility:hidden}}
` : `
.rxf-cae{z-index:-1}
.rxf-cae .rxf-2,.rxf-cae b:nth-of-type(n+2){display:none}
body.rxf #barra{position:relative;padding-bottom:34px}
body.rxf #barra .rxf-luces{position:absolute;left:0;right:0;bottom:0;pointer-events:none}
body.rxf #conectar{position:relative}
body.rxf #conectar .rxf-luces{position:absolute;left:0;right:0;top:env(safe-area-inset-top,0px);margin:0}
body.rxf .vista>.rxf-saludo{margin:0 0 10px;text-align:center}
body.rxf.jugando :is(.rxf-capa,.rxf-cae){display:none}
@media (orientation:landscape) and (max-height:500px){body.rxf #conectar .rxf-luces{display:none}body.rxf #barra{padding-bottom:22px}body.rxf #barra .rxf-luces{height:22px}body.rxf .rxf-luces i{background-size:104px 22px}}
`);
  document.head.append(st);

  /* ---------- piezas ---------- */
  let piezas = null;
  const capa = (clase, html) => { const e = el("div", clase); e.setAttribute("aria-hidden", "true"); e.innerHTML = html; return e; };
  function montar() {
    if (piezas) return piezas;
    const luces = capa("rxf-capa rxf-luces", '<i class="rxf-0"></i><i class="rxf-a"></i><i class="rxf-b"></i>');
    const cae = capa("rxf-cae", '<i class="rxf-1"></i><i class="rxf-2"></i><b></b><b></b><b></b>');
    const fondo = document.getElementById("fondo");
    fondo ? fondo.after(cae) : document.body.prepend(cae);
    const fig = capa("rxf-capa rxf-figura", "");
    if (PC) { document.body.append(luces); document.querySelector(".nav-hueco")?.append(fig); }
    else { document.getElementById("barra")?.append(luces); document.getElementById("conectar")?.append(luces.cloneNode(true)); }
    return (piezas = { cae, fig });
  }
  function vestir(f) {
    const p = montar(), b = document.body.style;
    if (f.id === "anio") { const d = hoy(); GORROS.gala[2] = gala(d.getFullYear() + (d.getMonth() ? 1 : 0)); }
    const [g0, ga, gb] = f.guirnalda(), [c1, c2] = f.caen();
    Object.entries({ g0, ga, gb, c1, c2 }).forEach(([k, x]) => b.setProperty("--rxf-" + k, x));
    p.fig.innerHTML = f.figura();
    p.cae.querySelectorAll("b").forEach(x => { x.innerHTML = f.fuegos ? fuego(f.fuegos) : ""; x.hidden = !f.fuegos; });
  }

  // Saludo (la Navidad pone el suyo) y botón del regalo, bajo el título de Inicio; se reponen porque el Inicio se redibuja.
  const sitios = () => PC ? [document.querySelector("#pag-inicio .rxi-cab h1")?.parentElement || document.querySelector("#pag-inicio .cabecera-inicio > div")]
    : [...document.querySelectorAll('#vistas > :is([data-vista="telefono"],[data-vista="jugar"])')];
  function ponerSaludo() {
    const f = activa(), texto = saludo(f);
    for (const s of sitios()) {
      if (!s) continue;
      let p = s.querySelector(":scope > .rxf-saludo");
      if (!texto) { p?.remove(); continue; }
      if (!p) { p = el("p", "rxf-saludo"); PC ? s.insertBefore(p, s.querySelector(":scope > .rxf-regalo")) : s.prepend(p); }
      // Solo si cambió: el traductor de la app reescribe el texto y no hay que pisarlo en bucle.
      if (p.dataset.es !== texto) { p.dataset.e = f.emoji; p.textContent = p.dataset.es = texto; }
    }
    ponerBoton();
  }
  function ponerBoton() {
    if (!PC) return;
    const s = sitios()[0], hay = !!regaloPendiente();
    // El Inicio tiene dos cabeceras (diseño nuevo y clásico): no puede quedar un botón viejo en la otra.
    document.querySelectorAll(".rxf-regalo").forEach(x => { if (!hay || x.parentElement !== s) x.remove(); });
    if (!s || !hay) return;
    let b = s.querySelector(":scope > .rxf-regalo");
    if (!b) { b = el("button", "boton rxf-regalo"); b.type = "button"; b.onclick = abrirRegalo; s.append(b); }
    const t = "🎁 Abrir tu regalo"; if (b.dataset.es !== t) b.textContent = b.dataset.es = t;
  }

  function colores() {
    const f = activa(), b = document.body;
    if (!f || f.id === "navidad" || v["nav.colores"] === false) return;
    if ((v["col.paleta"] || "auto") !== "auto" || (v["ui.acento"] || "auto") !== "auto" || (v["col.acento2"] || "auto") !== "auto" || (!PC && v["col.acento"])) return;
    const c = f.colores, a = PC ? c.accent : c.accentM, n = parseInt(a.slice(1), 16);
    Object.entries({ "--accent": a, "--accent2": c.accent2, "--on-accent": PC ? c.on : "#0b0714", "--glow": `0 0 24px rgba(${n >> 16},${n >> 8 & 255},${n & 255},.45)` }).forEach(([k, x]) => b.style.setProperty(k, x));
    conColor = true;
  }

  /** Primero se limpia: si lo que estaba pintado sale (o cambia), se le quitan sus colores antes de pintar lo nuevo. */
  function antes(nuevo) {
    v = nuevo || {};
    if (!pintada) return;
    if (PC) { if (cual() !== pintada && Object.keys(v).length) { root.RexColores?.aplicar(v); conColor = false; } }
    else if (conColor) { ["--accent", "--accent2", "--on-accent", "--glow"].forEach(k => document.body.style.removeProperty(k)); conColor = false; if (v["col.acento"]) document.body.style.setProperty("--accent", v["col.acento"]); }
  }
  function despues() {
    const era = pintada, id = cual(), f = ficha(id), cl = document.body.classList;
    const deco = !!f && id !== "navidad";
    pintada = id;
    cl.toggle("rxf", deco); cl.toggle("rxf-sube", deco && !!f.sube);
    cl.toggle("rxf-sin-cae", v["nav.nieve"] === false || !!v["nav.ahorro"]);
    cl.toggle("rxf-quietas", v["nav.luces"] === "quietas" || !!v["nav.ahorro"]);
    if (deco && (era !== id || !piezas || id === "anio")) vestir(f);
    colores();
    ponerSaludo();
    const raiz = PC && document.getElementById("pag-inicio");
    if (f && raiz && !vigia) { vigia = new MutationObserver(ponerSaludo); vigia.observe(raiz, { childList: true, subtree: true }); }
    else if (!f) { vigia?.disconnect(); vigia = null; }
    // El perfil llega después de cargar: cuando cambia (o su país), se vuelve a mirar.
    if (PC && sinOyente && root.RexPremios) { sinOyente = false; root.RexPremios.alCambiar(alCambiarPerfil); }
    if (era !== id) root.RexCompanero?.pintarGorro?.();
  }
  function alCambiarPerfil() {
    const p = root.RexPremios.perfil(), k = p ? `${p.id}-${p.pais || ""}` : "";
    if (k !== perfilVisto) { perfilVisto = k; root.RexNavidad?.aplicar(); } else ponerBoton();
  }
  if (PC) addEventListener("load", () => document.addEventListener("rex-tema-cambiado", colores));

  root.RexFiestas = { hoy, cual, activa, saludo, antes, despues, porFecha, paisDe, regaloPendiente, cobrar, abrirRegalo, FIESTAS, PAISES, GORROS };

  const AJ = root.RexAjustes;
  if (PC && AJ) {
    AJ.sumarAjuste({ k: "fie.modo", c: "apariencia", t: "lista", e: "Fiestas", d: "REX se decora solo en las fiestas mundiales y las de tu país. También puedes dejar una puesta.", def: "auto", ops: [["auto", "Según la fecha"], ["no", "Ninguna"], ...FIESTAS.map(f => [f.id, f.nombre])] });
    AJ.sumarAjuste({ k: "fie.pais", c: "apariencia", t: "lista", e: "País de las fiestas", d: "De qué país son las fiestas que celebra REX.", def: "perfil", ops: [["perfil", "El de mi perfil"], ["mundo", "Solo mundiales"], ...PAISES] });
  }
})(window);
