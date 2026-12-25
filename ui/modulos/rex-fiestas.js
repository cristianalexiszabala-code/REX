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
  // La misma, con franjas verticales (la del Perú va así).
  const banderaV = (i, franjas) => { const x = 20 + i * 40, w = 22 / franjas.length; return franjas.map((c, k) => `<rect x="${x - 11 + w * k}" y="9" width="${w + .2}" height="18" fill="${c}"/>`).join("") + `<path d="M${x - 12} 8.5H${x + 12}" stroke="#fff" stroke-width="1.2" opacity=".7"/>`; };
  const hoja = c => `<path d="M0-8C5-6 8-1 5 4C3 7 1 6 0 9C-1 6-3 7-5 4C-8-1-5-6 0-8Z" fill="${c}"/><path d="M0-6V9" stroke="#5a2d12" stroke-width=".7" opacity=".6" fill="none"/>`;
  const murcielago = c => `<path d="M0-3C2-5 3-4 3-2C7-6 11-4 13 1C10 0 9 1 8 3C6 1 5 1 3 3C2 1-2 1-3 3C-5 1-6 1-8 3C-9 1-10 0-13 1C-11-4-7-6-3-2C-3-4-2-5 0-3Z" fill="${c}"/>`;
  const nada = () => ["none", "none"];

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
    mono: ["Moño de corazón", 0, ["rr.......rr", "rrr.....rrr", "rrrr.h.rrrr", "rrrrhhhrrrr", "rrrr.h.rrrr", "rrr.....rrr", "rr.......rr"], { r: "#e0245e", h: "#ff9ecb" }],
    bruja: ["Sombrero de bruja", 0, ["........v..", ".......vv..", "......vv...", ".....vvv...", "....vvvvv..", "...ooyyoo..", "...vvvvvv..", "vvvvvvvvvvv"], { v: "#6b3fb5", o: "#ff8a1f", y: "#ffd23d" }],
    barras: ["Sombrero de barras y estrellas", 0, ["..wwwwwww..", "..rwrwrwr..", "..rwrwrwr..", "..rwrwrwr..", "..bwbbwbb..", "..bbbwbbb..", "rrrrrrrrrrr"], { r: "#d7263d", w: "#ffffff", b: "#2b4ca0" }],
    peregrino: ["Sombrero de peregrino", 0, ["..kkkkkkk..", "..kkkkkkk..", "..kkkkkkk..", "..kkkkkkk..", "..bbyyybb..", "..bbybybb..", "..bbyyybb..", "kkkkkkkkkkk"], { k: "#3a2c34", b: "#8a5a2a", y: "#ffd23d" }],
    antifaz: ["Antifaz con plumas", 0, ["..g..y..g..", "..gg.y.gg..", "...g.y.g...", ".vvvvvvvvv.", "vvwkvvvkwvv", "vvwwvvvwwvv", ".vvv...vvv."], { v: "#8a3ffc", g: "#2fbf6a", y: "#ffd23d", w: "#ffffff", k: "#241a33" }],
    llanero: ["Sombrero llanero", 0, ["...ccccc...", "..ccccccc..", "..ccccccc..", "..kkkkkkk..", "..ccccccc..", "ccccccccccc", ".dd.....dd."], { c: "#b8793f", k: "#2b2420", d: "#7a4a26" }],
    inca: ["Corona del Inca", 0, ["..r..y..r..", "..rr.y.rr..", "..rg.y.gr..", "...gyyyg...", ".yyyyyyyyy.", ".yrybyryry.", ".yyyyyyyyy."], { r: "#d7263d", y: "#ffd23d", g: "#2fbf6a", b: "#2f6fe0" }],
    chullo: ["Chullo", 0, [".....w.....", "....www....", "...rrrrr...", "..rwrwrwr..", "..yyyyyyy..", ".rgrgrgrgr.", ".rrrrrrrrr.", ".rr.....rr.", ".y.......y."], { w: "#ffffff", r: "#d7263d", y: "#ffd23d", g: "#2fbf6a" }],
    galera: ["Galera con escarapela", 0, ["..kkkkkkk..", "..kkkkkkk..", "..kkkkkcc..", "..kkkkcwwc.", "..kkkkkcc..", "..bbbbbbb..", "kkkkkkkkkkk"], { k: "#2b2636", b: "#5a5470", c: "#74acdf", w: "#ffffff" }],
    boina: ["Boina con escarapela", 0, [".....k.....", "...rrrrr...", ".rrrrrrrrr.", "rrrrrrrccrr", "rrrrrrcwwcr", ".rrrrrrccr.", "..kkkkkkk.."], { r: "#3b3355", k: "#241a33", c: "#74acdf", w: "#ffffff" }],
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
    Object.assign(F("valentin", "San Valentín", "💘", null, fijo(2, 10, 2, 14), "¡Feliz San Valentín!", "#c81e4a", "#ff8fab", "#ffffff", "#ff6b8f"), {
      gorro: "mono", regalo: { objetos: ["g.mono", "cojin"], caja: "comun" },
      caen: () => { const c = (i, az) => corazon(0, 0, +(.7 + az() * .7).toFixed(2), ["#ff4d6d", "#ff8fab", "#e0245e"][i % 3]); return [reparto(300, 13, c, .6, 214), reparto(420, 8, c, .4, 140)]; },
      guirnalda: () => guirnalda(i => { const x = 20 + i * 40, c = i % 2 ? "#ff8fab" : "#ff2d5f"; return `<path d="M${x} 8v5" stroke="#8a3a5a"/>` + corazon(x, 21, i % 2 ? 1.1 : 1.45, c) + corazon(x - 3, 17, .28, "#fff", .85); }, i => i % 2 ? "#ffd1e0" : "#ff2d5f", "#8a3a5a"),
      figura: () => figura(`<defs>${grad("rxl-v", "#bfe6ff", "#5f86b0")}${grad("rxl-r", "#ff4d6d", "#a3123c")}${halo("rxl-h", "#ff8fab", .7)}</defs>${sombra}<circle cx="32" cy="28" r="27" fill="url(#rxl-h)"/><path d="M32 30V70" stroke="#2c8a45" stroke-width="2.6"/><path d="M32 52C22 52 18 44 18 42C28 40 32 46 32 52ZM32 60C41 60 46 53 46 50C37 49 32 54 32 60Z" fill="#37a85a"/><path d="M19 20C19 10 27 7 32 13C37 7 45 10 45 20C45 30 38 35 32 35S19 30 19 20Z" fill="url(#rxl-r)"/><path d="M32 16C26 15 24 22 29 26C34 30 41 24 38 19C36 16 31 18 31 21C31 24 35 24 35 22" fill="none" stroke="#ff9db5" stroke-width="1.4" stroke-linecap="round"/><path d="M19 22C22 32 28 35 32 35S42 32 45 22C40 27 36 28 32 27S23 27 19 22Z" fill="#c2184a"/><path d="M14 46C14 40 20 40 20 34H44C44 40 50 40 50 46V70Q50 76 44 76H20Q14 76 14 70Z" fill="url(#rxl-v)" opacity=".32" stroke="#cfeaff" stroke-width="1.6"/><path d="M19 48V68" stroke="#fff" stroke-width="2" stroke-linecap="round" opacity=".7"/><path d="M18 33H46" stroke="#cfeaff" stroke-width="3" stroke-linecap="round"/><g class="rxf-a">${corazon(9, 22, .8, "#ff4d6d")}</g><g class="rxf-b">${corazon(55, 40, .9, "#ff8fab")}</g>`),
    }),
    Object.assign(F("halloween", "Halloween", "🎃", null, fijo(10, 24, 10, 31), "¡Feliz Halloween!", "#ff8a1f", "#b78bff", "#0b0714"), {
      gorro: "bruja", regalo: { objetos: ["g.bruja", "calabazota"], caja: "comun" },
      caen: () => { const m = (i, az) => `<g transform="scale(${(.7 + az() * .6).toFixed(2)})">${murcielago(i % 2 ? "#8a63d8" : "#6a4aa8")}</g>`; return [reparto(300, 7, m, .7, 31), reparto(420, 5, m, .45, 666)]; },
      guirnalda: () => guirnalda(i => { const x = 20 + i * 40; return i % 2 ? `<path d="M${x} 9v5" stroke="#6b4a9a"/><g transform="translate(${x} 19)">${murcielago("#a678ff")}<circle cx="-1.4" cy="-1" r=".8" fill="#fff"/><circle cx="1.4" cy="-1" r=".8" fill="#fff"/></g>` : `<path d="M${x} 9v4" stroke="#2c8a45" stroke-width="2"/><ellipse cx="${x}" cy="21" rx="11" ry="9" fill="#ff8a1f"/><ellipse cx="${x}" cy="21" rx="5" ry="9" fill="none" stroke="#c85f08" stroke-width="1"/><path d="M${x - 7} 20l3-4 2 4zM${x + 2} 20l2-4 3 4zM${x - 6} 24q6 5 12 0l-3 0-1.5 2-1.5-2-1.500 2-1.5-2z" fill="#3a1602"/>`; }, i => i % 2 ? "#b78bff" : "#ffb04a", "#5a4a7a"),
      figura: () => figura(`<defs>${grad("rxh-c", "#ffa23a", "#d9600a")}${halo("rxh-h", "#ffb347", .85)}${halo("rxh-y", "#fff3a0", 1)}</defs>${sombra}<circle cx="32" cy="50" r="30" fill="url(#rxh-h)"/><path d="M30 31C30 24 33 20 39 19L40 23C36 24 35 27 36 31Z" fill="#3f8f45"/><ellipse cx="32" cy="53" rx="28" ry="23" fill="url(#rxh-c)"/><g fill="none" stroke="#b34e06" stroke-width="1.4" opacity=".8"><ellipse cx="32" cy="53" rx="17" ry="23"/><ellipse cx="32" cy="53" rx="7" ry="23"/></g><g fill="#3a1602"><path d="M14 49L21 39L27 50ZM37 50L43 39L50 49ZM29 56L32 51L35 56Z"/><path d="M13 58Q32 68 51 58Q47 72 32 72T13 58Z"/></g><g class="rxf-a" fill="#ffe27a"><path d="M16 48L21 42L25 48ZM39 48L43 42L48 48Z"/><path d="M17 61Q32 69 47 61L43 64L40 62L37 68L34 65L31 68L28 65L25 67L22 62Z"/></g><g transform="translate(12 16)">${murcielago("#a678ff")}</g><g transform="translate(52 28) scale(.7)">${murcielago("#8a63d8")}</g>`),
    }),
    Object.assign(F("indep-us", "4 de julio", "🇺🇸", ["US"], fijo(7, 1, 7, 4), "¡Feliz 4 de julio!", "#c1272d", "#8fb0ff", "#ffffff", "#ff6b70"), {
      gorro: "barras", regalo: { objetos: ["g.barras"], caja: "comun" }, caen: nada, fuegos: ["#ff4b55", "#ffffff", "#5b86ff"],
      guirnalda: () => guirnalda(i => i % 2 ? bandera(i, ["#d7263d", "#ffffff", "#d7263d", "#ffffff", "#d7263d"]) : banderin(i, ["#2b4ca0"], estrella(20 + i * 40, 15, 5, "#fff")), i => ["#8fb0ff", "#ff6b70"][i % 2], "#8a8aa8"),
      figura: () => { const cohete = (x, y, g, c) => `<g transform="translate(${x} ${y}) rotate(${g})"><path d="M0 12V30" stroke="#b8905a" stroke-width="1.6"/><path d="M-5-8H5V12H-5Z" fill="${c}"/><path d="M-5-2H5M-5 5H5" stroke="#fff" stroke-width="2.4"/><path d="M-6-8L0-19L6-8Z" fill="#2b4ca0"/><g class="rxf-a"><path d="M-3 13L0 22L3 13Z" fill="#ffd23d"/></g></g>`;
        return figura(`<defs>${grad("rxu-e", "#ffffff", "#c9d4f2")}${halo("rxu-h", "#8fb0ff", .8)}</defs>${sombra}<circle cx="32" cy="34" r="30" fill="url(#rxu-h)"/>${cohete(14, 48, -18, "#d7263d")}${cohete(50, 48, 18, "#d7263d")}${estrella(32, 34, 25, "#2b4ca0")}${estrella(32, 34, 19, "url(#rxu-e)")}${estrella(32, 34, 10, "#d7263d")}<g class="rxf-b">${estrella(10, 12, 4, "#fff")}${estrella(54, 10, 3, "#ff6b70")}</g>`); },
    }),
    Object.assign(F("gracias-us", "Acción de Gracias", "🦃", ["US"], a => { const j = enesimo(a, 11, 4, 4); return [mas(j, -3), mas(j, 3)]; }, "¡Feliz Día de Acción de Gracias!", "#e07b22", "#f0c27a", "#0b0714"), {
      gorro: "peregrino", regalo: { objetos: ["g.peregrino"], caja: "comun" },
      caen: () => { const h = (i, az) => `<g transform="scale(${(.7 + az() * .6).toFixed(2)}) rotate(${Math.round(az() * 160 - 80)})">${hoja(["#e07b22", "#c2452a", "#e8b033", "#9a5a2a"][i % 4])}</g>`; return [reparto(300, 13, h, .75, 1123), reparto(420, 8, h, .5, 2611)]; },
      guirnalda: () => guirnalda(i => { const x = 20 + i * 40; return `<g transform="translate(${x} 18) rotate(${i % 2 ? 24 : -24}) scale(1.35)">${hoja(["#e07b22", "#c2452a", "#e8b033", "#a8642c"][i])}</g>`; }, i => ["#ffb04a", "#ff7a5a", "#ffd86b", "#e8a05a"][i], "#6b4a2a"),
      figura: () => figura(`<defs>${grad("rxg-c", "#a8642c", "#6b3a1a")}</defs>${sombra}${[["#c2452a", -68], ["#e07b22", -45], ["#e8b033", -22], ["#c2452a", 0], ["#e8b033", 22], ["#e07b22", 45], ["#c2452a", 68]].map(([c, g]) => `<g transform="rotate(${g} 32 52)"><ellipse cx="32" cy="34" rx="7" ry="16" fill="${c}"/><ellipse cx="32" cy="27" rx="3.6" ry="6" fill="#ffd86b"/><ellipse cx="32" cy="24" rx="2.2" ry="3" fill="#2c6a4a"/></g>`).join("")}<ellipse cx="32" cy="59" rx="18" ry="16" fill="url(#rxg-c)"/><path d="M18 56Q14 66 24 70Q27 62 24 55ZM46 56Q50 66 40 70Q37 62 40 55Z" fill="#8a4c22"/><circle cx="32" cy="40" r="10" fill="url(#rxg-c)"/><g fill="#fff"><circle cx="28" cy="38" r="3"/><circle cx="36" cy="38" r="3"/></g><g fill="#1a1226"><circle cx="28.5" cy="38.5" r="1.5"/><circle cx="35.500" cy="38.5" r="1.5"/></g><path d="M29 43L32 49L35 43Z" fill="#ffb02e"/><path d="M34 45C37 48 37 53 35 54S32 50 34 45Z" fill="#d7263d"/><path d="M26 74v3h-4M38 74v3h4" stroke="#e8902a" stroke-width="2" fill="none" stroke-linecap="round"/>`),
    }),
    Object.assign(F("carnaval-ve", "Carnaval", "🎊", ["VE"], carnaval, "¡Feliz Carnaval!", "#8a3ffc", "#ffd23d", "#ffffff", "#b58aff"), {
      gorro: "antifaz", regalo: { objetos: ["g.antifaz"], caja: "comun" }, caen: () => confeti(["#ffd23d", "#8a3ffc", "#2fbf6a", "#ff5ca8", "#4aa8ff"]),
      guirnalda: () => guirnalda(i => { const x = 20 + i * 40; return i % 2 ? `<path d="M${x - 2} 8q9 4-1 8t0 8q9 3 2 8" fill="none" stroke="${i === 1 ? "#ffd23d" : "#2fbf6a"}" stroke-width="2.6" stroke-linecap="round"/>` : `<path d="M${x} 9v5" stroke="#6b4a9a"/><path d="M${x - 13} 15Q${x} 11 ${x + 13} 15Q${x + 13} 27 ${x + 4} 25Q${x} 20 ${x - 4} 25Q${x - 13} 27 ${x - 13} 15Z" fill="${i ? "#ff5ca8" : "#8a3ffc"}"/><ellipse cx="${x - 6}" cy="19" rx="3" ry="2" fill="#1a1226"/><ellipse cx="${x + 6}" cy="19" rx="3" ry="2" fill="#1a1226"/><path d="M${x - 13} 15Q${x} 11 ${x + 13} 15" fill="none" stroke="#ffd23d" stroke-width="1.6"/>`; }, i => ["#b58aff", "#ffd23d", "#ff8ac4", "#7ee787"][i], "#6b4a9a"),
      figura: () => figura(`<defs>${grad("rxk-m", "#a866ff", "#5a1fb8")}</defs>${sombra}${[["#2fbf6a", -46], ["#ffd23d", -22], ["#ff5ca8", 2], ["#4aa8ff", 26], ["#ffd23d", 48]].map(([c, g]) => `<g transform="rotate(${g} 32 46)"><path d="M32 42C22 30 24 10 32 3C40 10 42 30 32 42Z" fill="${c}"/><path d="M32 6V42" stroke="#fff" stroke-width=".9" opacity=".7"/></g>`).join("")}<path d="M4 38Q18 29 32 36Q46 29 60 38Q61 58 47 60Q39 60 36 52Q32 46 28 52Q25 60 17 60Q3 58 4 38Z" fill="url(#rxk-m)" stroke="#ffd23d" stroke-width="2"/><g fill="#1a1226"><path d="M12 45Q19 39 25 46Q19 52 12 45ZM52 45Q45 39 39 46Q45 52 52 45Z"/></g>${estrella(32, 37, 4.5, "#ffd23d")}<path d="M55 55Q60 66 54 70T56 78" fill="none" stroke="#ffd23d" stroke-width="1.6"/><g class="rxf-a"><circle cx="14" cy="70" r="2" fill="#ff5ca8"/><circle cx="34" cy="68" r="1.6" fill="#7ee787"/></g><g class="rxf-b"><circle cx="24" cy="74" r="1.8" fill="#ffd23d"/><circle cx="46" cy="73" r="2" fill="#4aa8ff"/></g>`),
    }),
    Object.assign(F("indep-ve", "5 de julio", "🇻🇪", ["VE"], fijo(7, 2, 7, 5), "¡Viva Venezuela!", "#ffcc00", "#6b9bff", "#0b0714"), {
      gorro: "llanero", regalo: { objetos: ["g.llanero"], caja: "comun" }, caen: () => confeti(["#ffcc00", "#2f5fd6", "#e0203a"]),
      guirnalda: () => guirnalda(i => { const x = 20 + i * 40; return bandera(i, ["#ffcc00", "#1c3f94", "#cf142b"], [-5, 0, 5].map(d => estrella(x + d, d ? 18.6 : 17.4, 1.8, "#fff")).join("")); }, () => "#ffe27a", "#8a7a3a"),
      figura: () => { const flor = (x, y, r, c) => `<circle cx="${x}" cy="${y}" r="${r}" fill="${c}"/>`;
        return figura(`<defs>${grad("rxw-t", "#8a5a34", "#4f2f1a", 1, 0)}${halo("rxw-h", "#ffe27a", .7)}</defs>${sombra}<circle cx="32" cy="26" r="30" fill="url(#rxw-h)"/><path d="M28 77C30 62 29 52 25 42L18 33L21 31L28 39L30 27L34 27L35 41L44 31L47 33L38 46C35 56 35 66 37 77Z" fill="url(#rxw-t)"/>${[[16, 26, 12, "#f0b400"], [48, 26, 12, "#f0b400"], [32, 16, 15, "#ffcc00"], [23, 34, 8, "#ffcc00"], [43, 35, 8, "#ffcc00"], [32, 30, 9, "#ffd633"]].map(q => flor(...q)).join("")}${[[12, 22], [20, 16], [28, 8], [38, 10], [46, 20], [54, 27], [33, 20], [22, 30], [42, 30], [15, 33], [49, 35], [30, 36]].map(([x, y]) => flor(x, y, 2.6, "#fff0a0") + flor(x, y, 1, "#e07b22")).join("")}<g class="rxf-a">${flor(8, 52, 2.2, "#ffcc00")}${flor(52, 62, 2, "#ffd633")}</g><g class="rxf-b">${flor(55, 48, 2.4, "#ffcc00")}${flor(13, 66, 1.8, "#ffd633")}</g><path d="M12 76Q22 72 30 76M36 76Q46 72 54 76" stroke="#ffcc00" stroke-width="2.4" fill="none" stroke-linecap="round"/>`); },
    }),
    Object.assign(F("inti", "Inti Raymi", "☀️", ["PE"], fijo(6, 20, 6, 24), "¡Feliz Inti Raymi!", "#f2b01e", "#ff7a63", "#0b0714"), {
      gorro: "inca", regalo: { objetos: ["g.inca", "solinca"], caja: "comun" }, sube: true,
      caen: () => { const c = (i, az) => i % 3 === 0 ? `<path d="M0-12V12" stroke="#ffd23d" stroke-width="1.6" stroke-linecap="round" opacity=".8"/>` : halo("s", "#ffc64a", .95) + `<circle r="${(4 + az() * 4).toFixed(1)}" fill="url(#s)"/><circle r="1.4" fill="#fff3c4"/>`; return [reparto(300, 13, c, .75, 621), reparto(420, 9, c, .5, 2406)]; },
      guirnalda: () => guirnalda(i => { const x = 20 + i * 40, c = ["#d7263d", "#f2b01e", "#1f8a6a", "#c2461f"][i]; return banderin(i, [c], `<path d="M${x - 9} 14l3-3 3 3 3-3 3 3 3-3 3 3" fill="none" stroke="#fff3c4" stroke-width="1.4"/><path d="M${x} 17l4 4-4 4-4-4z" fill="#fff3c4"/>`); }, i => ["#ff6b5a", "#ffd23d", "#5fe0b0", "#ff9a4d"][i], "#8a6a2a"),
      figura: () => { const rayos = Array.from({ length: 16 }, (_, i) => `<g transform="rotate(${i * 22.5} 32 34)">${i % 2 ? `<path d="M30 14L32 6L34 14Z" fill="#e8902a"/>` : `<path d="M28 15L32 2L36 15Z" fill="url(#rxi-o)"/>`}</g>`).join("");
        return figura(`<defs>${grad("rxi-o", "#ffe27a", "#d98e0a")}${halo("rxi-h", "#ffc64a", .85)}</defs>${sombra}<circle cx="32" cy="34" r="31" fill="url(#rxi-h)"/><g class="rxf-a">${rayos}</g><circle cx="32" cy="34" r="21" fill="url(#rxi-o)"/><circle cx="32" cy="34" r="17" fill="none" stroke="#a8610a" stroke-width="1.4" stroke-dasharray="4 2.400"/><g fill="#6b3a06"><path d="M21 30h8v3h-8zM35 30h8v3h-8z"/><path d="M30 33h4l1.500 9h-7z" opacity=".75"/><path d="M23 45h18v3h-3v2h-3v-2h-6v2h-3v-2h-3z"/></g><g fill="#fff3c4"><path d="M23 30.500h3v2h-3zM38 30.500h3v2h-3z"/></g><path d="M18 76h28l-3-7H21ZM23 69h18l-3-7H26Z" fill="#a8763a"/><path d="M20 74h24M25 67h14" stroke="#6b4a1f" stroke-width="1"/>`); },
    }),
    Object.assign(F("patrias-pe", "Fiestas Patrias", "🇵🇪", ["PE"], fijo(7, 25, 7, 29), "¡Felices Fiestas Patrias!", "#c8102e", "#ffd7d7", "#ffffff", "#ff6b70"), {
      gorro: "chullo", regalo: { objetos: ["g.chullo"], caja: "comun" }, caen: () => confeti(["#e0203a", "#ffffff"]),
      guirnalda: () => guirnalda(i => banderaV(i, ["#d91023", "#ffffff", "#d91023"]), i => i % 2 ? "#ffffff" : "#ff5a66", "#8a5a5a"),
      figura: () => figura(`<defs>${grad("rxp-l", "#fff6e6", "#dcc3a0")}</defs>${sombra}<g fill="#c4a57c"><path d="M21 58h5v19h-5zM40 58h5v19h-5z"/></g><ellipse cx="33" cy="54" rx="21" ry="14" fill="url(#rxp-l)"/><path d="M16 60h5v17h-5zM34 60h5v17h-5z" fill="url(#rxp-l)"/><path d="M14 56C14 42 16 34 17 26L29 26C28 36 29 42 34 46Z" fill="url(#rxp-l)"/><path d="M15 9C13 4 16 2 18 3L20 14ZM27 9C29 4 26 2 24 3L22 14Z" fill="#dcc3a0"/><ellipse cx="21" cy="20" rx="11" ry="10" fill="url(#rxp-l)"/><ellipse cx="15" cy="24" rx="7" ry="5.500" fill="#f0e2c8"/><circle cx="21" cy="17" r="2" fill="#241a33"/><path d="M11 23l3 1M13 27q3 2 5 0" stroke="#6b4a3a" stroke-width="1.200" fill="none"/><path d="M28 6q4 6 0 10" stroke="#d91023" stroke-width="2" fill="none"/><circle cx="29" cy="17" r="2.600" fill="#2fbf6a"/><circle cx="12" cy="7" r="2.600" fill="#d91023"/><path d="M24 44h18l4 18H22Z" fill="#d91023"/><path d="M23 50h21M23 56h22" stroke="#ffd23d" stroke-width="2.400"/><path d="M24 62l1 5M31 62v5M38 62v5M45 62l-1 5" stroke="#ffd23d" stroke-width="1.600"/><g transform="translate(20 38)"><path d="M-3 3L-5 12L0 9L5 12L3 3Z" fill="#d91023"/><circle r="6" fill="#d91023"/><circle r="4" fill="#fff"/><circle r="2" fill="#d91023"/></g><path d="M53 50q8 0 6 10" stroke="#dcc3a0" stroke-width="5" fill="none" stroke-linecap="round"/>`),
    }),
    Object.assign(F("mayo-ar", "25 de Mayo", "🇦🇷", ["AR"], fijo(5, 22, 5, 25), "¡Feliz 25 de Mayo!", "#74acdf", "#ffc94d", "#0b0714"), {
      gorro: "galera", regalo: { objetos: ["g.galera"], caja: "comun" }, caen: () => confeti(["#74acdf", "#ffffff", "#74acdf", "#ffc94d"]),
      guirnalda: () => guirnalda(i => { const x = 20 + i * 40; return `<path d="M${x} 8v4" stroke="#4a6a8a"/><path d="M${x - 4} 24L${x - 7} 33L${x - 2} 30ZM${x + 4} 24L${x + 7} 33L${x + 2} 30Z" fill="#74acdf"/><circle cx="${x}" cy="20" r="9.500" fill="#74acdf"/><circle cx="${x}" cy="20" r="9.500" fill="none" stroke="#cfe8fb" stroke-width="1.400" stroke-dasharray="2 2"/><circle cx="${x}" cy="20" r="6" fill="#fff"/><circle cx="${x}" cy="20" r="2.600" fill="#74acdf"/>`; }, () => "#bfe0fa", "#4a6a8a"),
      figura: () => { const arco = (x, y) => `<path d="M${x} ${y + 12}V${y + 4}a4 4 0 0 1 8 0V${y + 12}Z" fill="#5a4030"/>`;
        return figura(`<defs>${grad("rxc-b", "#fffaf0", "#e3d3b4")}${grad("rxc-s", "#74acdf", "#bfe0fa")}${halo("rxc-h", "#74acdf", .7)}</defs>${sombra}<circle cx="32" cy="34" r="31" fill="url(#rxc-h)"/><path d="M26 34V20h12v14Z" fill="url(#rxc-b)"/><path d="M24 20q8-12 16 0Z" fill="#c2593a"/><path d="M32 2v10" stroke="#8a6a3a" stroke-width="1.200"/><path d="M32 3h9v2h-9z" fill="#74acdf"/><path d="M32 5h9v2h-9z" fill="#fff"/><path d="M32 7h9v2h-9z" fill="#74acdf"/><circle cx="32" cy="27" r="4" fill="#fff" stroke="#5a4030"/><path d="M32 27v-2.500M32 27h2" stroke="#241a33" stroke-width=".9"/><path d="M2 40L10 34H54L62 40Z" fill="#c2593a"/><path d="M4 40h56v36H4Z" fill="url(#rxc-b)"/><path d="M4 56h56" stroke="#b89a70" stroke-width="2"/>${[7, 18, 28, 38, 49].map(x => arco(x, 43)).join("")}${[7, 18, 49, 38].map(x => arco(x, 63)).join("")}<path d="M27 76V64a5 5 0 0 1 10 0v12Z" fill="#3f2a1e"/><path d="M2 76h60" stroke="#8a7a5a" stroke-width="2.400" stroke-linecap="round"/><g class="rxf-a">${estrella(8, 18, 3.600, "#ffc94d")}</g><g class="rxf-b">${estrella(55, 22, 3, "#fff")}</g>`); },
    }),
    Object.assign(F("indep-ar", "9 de Julio", "🇦🇷", ["AR"], fijo(7, 6, 7, 9), "¡Feliz Día de la Independencia!", "#74acdf", "#ffc94d", "#0b0714"), {
      gorro: "boina", regalo: { objetos: ["g.boina"], caja: "comun" }, caen: () => confeti(["#74acdf", "#ffffff"]),
      guirnalda: () => guirnalda(i => bandera(i, ["#74acdf", "#ffffff", "#74acdf"], `<circle cx="${20 + i * 40}" cy="18" r="2.600" fill="#f2b632"/>`), () => "#bfe0fa", "#4a6a8a"),
      figura: () => { const rayos = Array.from({ length: 16 }, (_, i) => `<path transform="rotate(${i * 22.5} 32 22)" d="M30.500 10L32 ${i % 2 ? 4 : 0}L33.500 10Z" fill="#f2b632"/>`).join("");
        return figura(`<defs>${grad("rxd-m", "#a8642c", "#5e3214", 1, 0)}${halo("rxd-h", "#ffc94d", .75)}</defs>${sombra}<circle cx="32" cy="22" r="24" fill="url(#rxd-h)"/><g class="rxf-a">${rayos}</g><circle cx="32" cy="22" r="11" fill="#f2b632"/><g fill="#7a4a06"><circle cx="28.500" cy="20" r="1.300"/><circle cx="35.500" cy="20" r="1.300"/></g><path d="M28 26q4 3 8 0" stroke="#7a4a06" stroke-width="1.300" fill="none"/><path d="M50 26L37 52" stroke="#d5d9e8" stroke-width="3.200" stroke-linecap="round"/><path d="M14 52C12 68 20 77 32 77S52 68 50 52Z" fill="url(#rxd-m)"/><ellipse cx="32" cy="51" rx="19" ry="5.500" fill="#d5d9e8"/><ellipse cx="32" cy="51" rx="15" ry="3.600" fill="#5f8a3a"/><path d="M16 62q16 7 32 0" stroke="#74acdf" stroke-width="4" fill="none"/><path d="M16 62q16 7 32 0" stroke="#fff" stroke-width="1.600" fill="none"/><path d="M38 49L37 53" stroke="#d5d9e8" stroke-width="3.200"/>`); },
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
.rxf-luces i{position:absolute;top:0;right:0;bottom:0;left:0;background-repeat:repeat-x;background-position:left top}
.rxf-luces .rxf-0{background-image:var(--rxf-g0)}
.rxf-luces .rxf-a{background-image:var(--rxf-ga)}
.rxf-luces .rxf-b{background-image:var(--rxf-gb)}
.rxf-luces .rxf-a,svg .rxf-a{animation:rxfLuz 1.8s ease-in-out infinite alternate}
.rxf-luces .rxf-b,svg .rxf-b{animation:rxfLuz 1.8s ease-in-out -1.8s infinite alternate}
@keyframes rxfLuz{0%,25%{opacity:.15}75%,100%{opacity:1}}
body.rxf:not(.rxf-sin-cae) .rxf-cae{display:block;position:fixed;top:0;right:0;bottom:0;left:0;overflow:hidden}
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
.rxf-velo{position:fixed;top:0;right:0;bottom:0;left:0;z-index:9000;display:grid;place-items:center;background:rgba(8,6,14,.8);padding:16px}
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
body.rxf.jugando .rxf-capa,body.rxf.jugando .rxf-cae{display:none}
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
    : [...document.querySelectorAll('#vistas > [data-vista="telefono"], #vistas > [data-vista="jugar"]')];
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
