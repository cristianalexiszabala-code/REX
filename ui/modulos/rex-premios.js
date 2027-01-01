// REX · Copyright (C) 2026 CAZU · Licencia GPL-3.0-or-later (ver LICENSE).
// Premios: huellas, cajas, misiones del día, racha, huevo, jefe de la semana, reto del mes, títulos y logros.
// Solo lógica y datos (la pantalla es rex-casita.js). Todo vive en el perfil (perfil.premios): cada perfil tiene lo suyo
// y viaja en «Exportar copia». Nada se compra con dinero: las cajas se ganan jugando y usando REX.
// Otros módulos: RexPremios?.dar({ huellas, caja, motivo }) y RexPremios?.evento("nombre", cantidad).
(function (root) {
  "use strict";
  const PRECIO = 100, HUEVO = 300, DIA = 86400000;
  const RAREZA = { comun: "Común", raro: "Raro", epico: "Épico", legendario: "Legendario" }, ORDEN = Object.keys(RAREZA);
  // Probabilidades en %, las mismas que se muestran en la pantalla.
  const CAJAS = {
    comun: { nombre: "Caja común", prob: { comun: 68, raro: 25, epico: 6, legendario: 1 } },
    rara: { nombre: "Caja rara", prob: { comun: 0, raro: 70, epico: 25, legendario: 5 } },
    epica: { nombre: "Caja épica", prob: { comun: 0, raro: 0, epico: 80, legendario: 20 } },
  };

  /* ---------- lo que se puede ganar ---------- */
  // tipo: mascota | piso (mueble) | pared (cuelga) | alfombra | papel | suelo | gorro
  const OBJETOS = {};
  const pon = (tipo, rareza, lista, extra) => lista.split(",").forEach(x => { const [id, nombre] = x.trim().split(":"); OBJETOS[id] = { id, nombre, tipo, rareza, ...extra }; });
  const caja = { caja: true };
  pon("mascota", "raro", "m.rana:Croa,m.pingu:Pingo,m.fantasma:Buu", caja);
  pon("mascota", "epico", "m.ajolote:Axi,m.pulpo:Tinto,m.robot:Bit", caja);
  pon("mascota", "legendario", "m.dragon:Chispa,m.kitsu:Kitsu", caja);
  pon("piso", "comun", "sofa:Sofá,mesa:Mesita,planta:Planta,cactus:Cactus,lampara:Lámpara,puf:Puf,peluche:Peluche,globo:Globo terráqueo", caja);
  pon("piso", "raro", "estante:Estante de libros,tele:Tele retro,pecera:Pecera,tocadiscos:Tocadiscos,cofre:Cofre,arbol:Bonsái", caja);
  pon("piso", "epico", "arcade:Máquina arcade,chimenea:Chimenea,telescopio:Telescopio", caja);
  pon("piso", "legendario", "pc:PC gamer,trono:Trono", caja);
  pon("pared", "comun", "reloj:Reloj,paisaje:Paisaje,banderines:Banderines,ventana:Ventana,espejo:Espejo", caja);
  pon("pared", "raro", "neon:Letrero REX,luces:Luces,guitarra:Guitarra", caja);
  pon("pared", "epico", "ventanaesp:Ventana al espacio", caja);
  pon("pared", "legendario", "portal:Portal", caja);
  pon("alfombra", "comun", "alfredonda:Alfombra redonda,alfrayas:Alfombra de rayas", caja);
  pon("alfombra", "raro", "alfestrella:Alfombra estrella", caja);
  pon("alfombra", "epico", "alfgalaxia:Alfombra galaxia", caja);
  pon("papel", "comun", "p.rayas:Rayas,p.lunares:Lunares,p.ladrillo:Ladrillo", caja);
  pon("papel", "raro", "p.nubes:Nubes,p.bosque:Bosque", caja);
  pon("papel", "epico", "p.estrellas:Noche estrellada,p.pixel:Pixeles", caja);
  pon("papel", "legendario", "p.oro:Salón dorado", caja);
  pon("suelo", "comun", "s.cuadros:Cuadros,s.cesped:Césped,s.baldosa:Baldosa", caja);
  pon("suelo", "raro", "s.arena:Arena,s.nieve:Nieve", caja);
  pon("suelo", "epico", "s.nube:Nube", caja);
  pon("suelo", "legendario", "s.neon:Pista neón", caja);
  pon("gorro", "comun", "g.chef:Chef,g.vaquero:Vaquero,g.conejo:Orejas de conejo", caja);
  pon("gorro", "raro", "g.vikingo:Vikingo,g.pirata:Pirata", caja);
  pon("gorro", "epico", "g.aureola:Aureola", caja);
  pon("gorro", "epico", "g.limo:Baba real,g.bug:Antenas,g.lag:Caracola,g.mimico:Tapa de cofre,g.calabaza:Calabaza,g.ojo:Tercer ojo", { jefe: true });

  // Regalos de las fiestas (rex-fiestas.js): sin «caja», así no salen de las cajas ni cuentan para los logros.
  const fiesta = (id, gorro, mueble, donde) => { pon("gorro", "epico", gorro, { fiesta: id }); if (mueble) pon(donde, "epico", mueble, { fiesta: id }); };
  fiesta("anio", "g.gala:Gala de Año Nuevo", "relojnoche:Reloj de medianoche", "pared");
  fiesta("velitas", "g.vela:Velita", "farolito:Farol de velitas", "piso");
  fiesta("barranquilla", "g.marimonda:Marimonda", "mascara:Máscara de Carnaval", "pared");
  fiesta("indep-co", "g.vueltiao:Sombrero vueltiao", "bandera-co:Bandera de Colombia", "pared");
  fiesta("amor-co", "g.corazones:Diadema de corazones");
  fiesta("valentin", "g.mono:Moño de corazón", "cojin:Cojín corazón", "piso");
  fiesta("halloween", "g.bruja:Sombrero de bruja", "calabazota:Calabaza encendida", "piso");
  fiesta("indep-us", "g.barras:Sombrero de barras y estrellas");
  fiesta("gracias-us", "g.peregrino:Sombrero de peregrino");
  fiesta("carnaval-ve", "g.antifaz:Antifaz con plumas");
  fiesta("indep-ve", "g.llanero:Sombrero llanero");
  fiesta("inti", "g.inca:Corona del Inca", "solinca:Sol inca", "pared");
  fiesta("patrias-pe", "g.chullo:Chullo");
  fiesta("mayo-ar", "g.galera:Galera con escarapela");
  fiesta("indep-ar", "g.boina:Boina con escarapela");

  // Regalo de lanzamiento (rex-lanzamiento.js): sin «caja». Solo están en la lista mientras dura el lanzamiento o si ya
  // se tienen (ver lanzamiento()); así sin fecha la casita se ve igual que siempre.
  const DESPEGUE = {};
  for (const [tipo, id, nombre] of [["piso", "cohete", "Cohete"], ["pared", "cuadrodespegue", "Cuadro del despegue"], ["gorro", "g.casco", "Casco espacial"]])
    DESPEGUE[id] = { id, nombre, tipo, rareza: "epico", lanzamiento: true };

  // Color especial para tu mascota: [nombre, oscuro, medio, claro]. Sale de los huevos.
  const BRILLOS = {
    oro: ["Oro", "#8a5a12", "#f2b632", "#fff2b0"], hielo: ["Hielo", "#3f7fb8", "#9fdcff", "#f4fdff"], neon: ["Neón", "#5b1fd6", "#ff3fc4", "#8dfff0"],
    lava: ["Lava", "#4a1220", "#ff5a2a", "#ffd35a"], sombra: ["Sombra", "#171425", "#3d3658", "#9a8fd0"], galaxia: ["Galaxia", "#241a5e", "#7a4fe0", "#ffc4f4"],
    menta: ["Menta", "#1f7a68", "#7fe6c4", "#f0fff8"], caramelo: ["Caramelo", "#a83a6e", "#ff9ecb", "#fff0d8"],
  };

  const JEFES = [
    { id: "limo", nombre: "Rey Limo", dice: "¡Todo queda pegajoso!", gorro: "g.limo" }, { id: "bug", nombre: "Bug Gigante", dice: "No soy un error, soy una función.", gorro: "g.bug" },
    { id: "lag", nombre: "Lag, el Caracol", dice: "Ya… casi… te… ataco…", gorro: "g.lag" }, { id: "mimico", nombre: "Don Mímico", dice: "Soy un cofre normal. Ábreme.", gorro: "g.mimico" },
    { id: "calabaza", nombre: "Calabaza Trasnochada", dice: "¡Una partida más y ya!", gorro: "g.calabaza" }, { id: "ojo", nombre: "Ojo Espía", dice: "Vi que no guardaste.", gorro: "g.ojo" },
  ];

  /* ---------- cariño: cada mascota gana sus propias cosas ---------- */
  // Nivel 1 cama, 2 juguete, 3 retrato, 4 tesoro, 5 casa dorada.
  const CARINO = [0, 20, 60, 140, 300], PROPIOS = ["cama", "juguete", "retrato", "tesoro"];

  /* ---------- fechas ---------- */
  const fecha = (d = new Date()) => `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")}`;
  const aDia = f => { const [a, m, d] = f.split("-").map(Number); return Math.round(Date.UTC(a, m - 1, d) / DIA); };
  const lunes = (d = new Date()) => { const x = new Date(d.getFullYear(), d.getMonth(), d.getDate()); x.setDate(x.getDate() - (x.getDay() + 6) % 7); return fecha(x); };
  const semilla = t => { let h = 2166136261; for (const c of t) h = Math.imul(h ^ c.charCodeAt(0), 16777619); return () => { h = Math.imul(h ^ (h >>> 15), 2246822507); h = Math.imul(h ^ (h >>> 13), 3266489909); h ^= h >>> 16; return (h >>> 0) / 4294967296; }; };

  /* ---------- estado ---------- */
  let con = null; // { perfil(), guardar(), revisarLogros(), mochi(), personaje() }
  const juegos = () => (typeof JUEGOS !== "undefined" ? JUEGOS : []); // eslint-disable-line no-undef
  const tr = s => (root.RexIdioma?.t ? root.RexIdioma.t(s) : s);
  const perfil = () => con?.perfil?.() || null;
  const personaje = () => con?.personaje?.() || "gato";
  const oyentes = new Set();
  let tGuardar = 0;
  function cambio() { clearTimeout(tGuardar); tGuardar = setTimeout(() => con?.guardar(), 400); oyentes.forEach(f => f()); }
  root.addEventListener?.("pagehide", () => { if (tGuardar) con?.guardar(); }); // cerrar REX justo después de ganar algo no lo pierde
  const VACIO = () => ({ h: 0, cajas: { comun: 0, rara: 0, epica: 0 }, abiertas: 0, sinEpico: 0, tengo: {}, carino: {}, casa: {}, act: {}, dia: null, racha: { n: 0, mejor: 0, ult: "", com: "", pagada: 0 },
    huevo: { min: 0, n: 0 }, jefe: null, reto: null, cromos: {}, titulo: "", gorro: "", miGorro: null, pintura: {}, brillos: {}, cobrados: {}, fiestas: {}, lanzamiento: {} });
  /** Estado del perfil activo, con el día, la semana y el mes al corriente. */
  function estado() {
    const p = perfil(); if (!p) return null;
    let e = p.premios;
    if (!e || typeof e !== "object") {
      e = p.premios = VACIO(); e.cajas.comun = 1; // regalo de bienvenida
      e.carino[personaje()] = Math.min(CARINO[3], Math.round((p.stats.minutos || 0) / 10)); // lo que ya jugaron juntos cuenta
      try { e.gorro = localStorage.getItem("rex.gorro") || ""; } catch (x) {}
    }
    const v = VACIO(); for (const k in v) if (e[k] === undefined) e[k] = v[k];
    if (e.dia?.f !== fecha()) e.dia = { f: fecha(), mis: sortearMisiones(p, e), tope: 0, mimos: 0, todas: false };
    if (e.jefe?.sem !== lunes()) {
      const a = e.jefe, max = !a ? 240 : Math.round(Math.max(120, Math.min(1200, a.max * (a.hp <= 0 ? 1.25 : .8))));
      const i = a ? (JEFES.findIndex(x => x.id === a.id) + 1) % JEFES.length : 0;
      e.jefe = { sem: lunes(), id: JEFES[i].id, max, hp: max };
    }
    if (e.reto && e.reto.mes !== fecha().slice(0, 7)) e.reto = null;
    return e;
  }

  /* ---------- misiones del día ---------- */
  // ev: qué la hace avanzar. con: solo sale si se cumple (y para las de «ids», a qué juegos vale).
  const MISIONES = [
    { id: "jugar20", t: "Juega 20 minutos", ev: "minutos", meta: 20 }, { id: "jugar45", t: "Juega 45 minutos", ev: "minutos", meta: 45 },
    { id: "estrena", t: "Juega 15 minutos algo que no has estrenado", ev: "minutos", meta: 15, ids: l => l.filter(j => !j.minutos_jugados) },
    { id: "retoma", t: "Juega 15 minutos algo que dejaste hace semanas", ev: "minutos", meta: 15, ids: l => l.filter(j => j.minutos_jugados && j.progreso !== "terminado" && Date.now() / 1000 - (j.ultima_vez || 0) > 14 * 86400) },
    { id: "favorito", t: "Juega 20 minutos uno de tus favoritos", ev: "minutos", meta: 20, ids: l => l.filter(j => j.favorito) },
    { id: "dos", t: "Abre dos juegos distintos", ev: "distinto", meta: 2, con: l => l.length > 1 },
    { id: "textos", t: "Traduce 200 textos", ev: "textos", meta: 200 }, { id: "guardar", t: "Edita una partida o usa un truco", ev: "guardados", meta: 1 },
    { id: "mimos", t: "Acaricia 3 veces a tu mascota", ev: "caricia", meta: 3, con: () => !!con?.mochi?.() }, { id: "decorar", t: "Mueve o pon algo en la casita", ev: "decorar", meta: 1 },
    // Estas solo salen si ya usaste esa parte de REX alguna vez.
    ...[["ruleta", "Deja que la ruleta elija un juego"], ["diario", "Escribe cómo te fue en un juego"], ["adivina", "Adivina un juego por su portada"], ["minijuego", "Juega un minijuego con tu mascota"], ["mejor-frase", "Elige una mejor traducción"], ["lista", "Mueve algo en tu lista de mejores"]]
      .map(([ev, t]) => ({ id: ev, t, ev, meta: 1, con: (l, e) => e.act[ev] > 0 })),
  ];
  function sortearMisiones(p, e) {
    const r = semilla(fecha() + p.id), l = juegos(), usados = new Set(), sale = [];
    const op = MISIONES.filter(m => (m.ids ? m.ids(l).length : m.con ? m.con(l, e) : true)).map(m => [r(), m]).sort((a, b) => a[0] - b[0]);
    for (const [, m] of op) { // una de cada clase para que no salgan tres de jugar
      const clase = m.ids ? "ids" : m.ev; if (usados.has(clase)) continue; usados.add(clase);
      sale.push({ id: m.id, n: 0, ...(m.ids && { ids: m.ids(l).slice(0, 40).map(j => j.id) }) }); if (sale.length === 3) break;
    }
    return sale;
  }
  const mision = id => MISIONES.find(m => m.id === id);
  function avanzarMisiones(e, ev, n, juegoId) {
    for (const x of e.dia.mis) {
      const m = mision(x.id); if (!m || m.ev !== ev || x.n >= m.meta || (x.ids && !x.ids.includes(juegoId))) continue;
      x.n = Math.min(m.meta, x.n + n);
      if (x.n >= m.meta) { e.act.misiones = (e.act.misiones || 0) + 1; sumarCarino(e, 5); dar({ huellas: 15, motivo: `${tr("Misión cumplida")}: ${tr(m.t)}` }); }
    }
    if (!e.dia.todas && e.dia.mis.length === 3 && e.dia.mis.every(x => x.n >= mision(x.id)?.meta)) { e.dia.todas = true; dar({ caja: "comun", motivo: tr("Las tres misiones de hoy") }); }
  }

  /* ---------- racha con comodín ---------- */
  const HITOS = { 3: "comun", 7: "rara", 14: "rara", 30: "epica", 60: "epica", 100: "epica" };
  function sumarRacha(e) {
    const r = e.racha, hoy = fecha(); if (r.ult === hoy) return;
    const van = r.ult ? aDia(hoy) - aDia(r.ult) : 99;
    if (van === 1) r.n++; else if (van === 2 && r.com !== lunes()) { r.com = lunes(); r.n++; root.aviso?.(tr("🃏 Tu comodín salvó la racha")); } else { r.n = 1; r.pagada = 0; }
    r.ult = hoy; r.mejor = Math.max(r.mejor, r.n);
    if (HITOS[r.n] && r.pagada < r.n) { r.pagada = r.n; dar({ caja: HITOS[r.n], motivo: `${tr("Racha de")} ${r.n} ${tr("días")}` }); }
  }
  /** Racha que se ve hoy: 0 si ya se perdió. */
  function racha() {
    const e = estado(); if (!e) return { n: 0, mejor: 0, comodin: true, hoy: false };
    const r = e.racha, van = r.ult ? aDia(fecha()) - aDia(r.ult) : 99, libre = r.com !== lunes();
    return { n: van <= 1 || (van === 2 && libre) ? r.n : 0, mejor: r.mejor, comodin: libre, hoy: van === 0, siguiente: Object.keys(HITOS).map(Number).find(x => x > r.n) || null };
  }

  /* ---------- dar premios ---------- */
  function sumarCarino(e, n) { const k = personaje(), a = nivelCarino(k); e.carino[k] = (e.carino[k] || 0) + n; const b = nivelCarino(k); if (b > a) avisar(b < 5 ? "Tu mascota ganó algo para su casa" : "¡Su casa ahora es dorada!", ""); }
  const nivelCarino = k => { const c = perfil()?.premios?.carino?.[k] || 0; return CARINO.filter(x => c >= x).length; };
  function avisar(titulo, detalle) { con?.avisar ? con.avisar(tr(titulo), detalle) : root.aviso?.(`🎁 ${tr(titulo)}${detalle ? ": " + detalle : ""}`); }
  function dar(x) {
    const e = estado(); if (!e || !x) return false;
    const h = Math.max(0, Math.min(500, Math.round(+x.huellas || 0))), c = CAJAS[x.caja] ? x.caja : null;
    e.h += h; if (h) e.act.huellas = (e.act.huellas || 0) + h; if (c) e.cajas[c]++;
    const sube = [h && `+${h} ${tr("huellas")}`, c && `+1 ${tr(CAJAS[c].nombre).toLowerCase()}`].filter(Boolean).join(" · ");
    if (sube && !x.callado) avisar(x.motivo || "Ganaste un premio", sube);
    cambio(); return !!sube;
  }

  /* ---------- lo que pasa en REX ---------- */
  let juegoAhora = null;
  /** Lo llama rex-perfiles.js cada vez que suma a las estadísticas (minutos, textos, traducciones…). */
  function registro(k, n) {
    const e = estado(); if (!e || !(n > 0)) return;
    const poco = x => { const v = Math.min(x, 20 - e.dia.tope); e.dia.tope += v; return v; }; // tope diario para lo que se puede repetir sin fin
    let h = 0, golpe = 0;
    if (k === "minutos") { h = Math.floor(n / 2); golpe = n; e.huevo.min = Math.min(HUEVO, e.huevo.min + n); sumarCarino(e, n / 10); if (juegoAhora) porMotor(e, juegoAhora, n); revisarReto(e, n); }
    else if (k === "textos") { h = Math.min(40, Math.floor(n / 50)); golpe = Math.min(200, n / 10); sumarCarino(e, Math.min(10, n / 100)); }
    else if (k === "traducciones") { h = poco(10); golpe = 20; const hr = new Date().getHours(); if (hr >= 22 || hr < 5) e.act.tradNoche = (e.act.tradNoche || 0) + 1; }
    else if (k === "cheats" || k === "guardados") { h = poco(2); golpe = 4; }
    if (h) { e.h += h; e.act.huellas = (e.act.huellas || 0) + h; }
    if (k === "minutos" || k === "textos") sumarRacha(e);
    pegar(e, golpe); avanzarMisiones(e, k, n, juegoAhora?.id); cambio();
  }
  function porMotor(e, j, n) { const m = String(j.motor || ""); const c = /rpg|wolf/i.test(m) ? "minRpg" : /ren'?py|tyrano|kirikiri|novel/i.test(m) ? "minNovela" : /unity|unreal|godot/i.test(m) ? "min3d" : ""; if (c) e.act[c] = (e.act[c] || 0) + n; const h = new Date().getHours(); if (h < 5) e.act.minNoche = (e.act.minNoche || 0) + n; }
  /** Cualquier actividad con nombre: cuenta para misiones, logros y el jefe. */
  function evento(ev, n = 1, juegoId) {
    const e = estado(); if (!e || !/^[\w-]{2,24}$/.test(ev)) return;
    if (ev === "caricia") { if (e.dia.mimos < 5) sumarCarino(e, 1); e.dia.mimos++; }
    e.act[ev] = (e.act[ev] || 0) + n; avanzarMisiones(e, ev, n, juegoId); con?.revisarLogros?.(); cambio();
  }
  function juegoAbierto(j) {
    juegoAhora = j ? { id: j.id, motor: j.motor } : null; const e = estado(); if (!e || !j) return;
    const v = (e.dia.vistos = e.dia.vistos || []); if (!v.includes(j.id)) { v.push(j.id); evento("distinto", 1); }
  }

  /* ---------- jefe de la semana ---------- */
  function pegar(e, n) {
    const j = e.jefe; if (!(n > 0) || j.hp <= 0) return;
    j.hp = Math.max(0, Math.round((j.hp - n) * 10) / 10); if (j.hp > 0) return;
    const f = JEFES.find(x => x.id === j.id); e.act.jefes = (e.act.jefes || 0) + 1; const nuevo = !e.tengo[f.gorro];
    if (nuevo) e.tengo[f.gorro] = Date.now(); dar({ caja: "rara", motivo: `${tr("Venciste a")} ${tr(f.nombre)}${nuevo ? " · " + tr("soltó un gorro") : ""}` }); root.RexVivos?.confeti();
  }

  /* ---------- huevo ---------- */
  function romperHuevo() {
    const e = estado(); if (!e || e.huevo.min < HUEVO) return null;
    const faltan = Object.keys(BRILLOS).filter(k => !e.brillos[k]); e.huevo = { min: 0, n: e.huevo.n + 1 };
    if (!faltan.length) { dar({ caja: "rara", motivo: tr("Huevo de mascota") }); return { caja: "rara" }; }
    const k = faltan[Math.floor(Math.random() * faltan.length)]; e.brillos[k] = Date.now(); con?.revisarLogros?.(); cambio(); return { brillo: k };
  }

  /* ---------- reto del mes ---------- */
  const candidatos = () => { const l = juegos().filter(j => j.progreso !== "terminado" && j.minutos_jugados > 0); return l.sort((a, b) => (b.progreso === "pausa") - (a.progreso === "pausa") || (a.ultima_vez || 0) - (b.ultima_vez || 0)).slice(0, 6); };
  function ponerReto(id, horas) { const e = estado(), j = juegos().find(x => x.id === id); if (!e || !j) return; e.reto = { mes: fecha().slice(0, 7), juego: id, nombre: j.nombre, meta: horas * 60, n: 0, fin: horas === 0 }; cambio(); }
  function ganarReto(e) { e.reto.listo = Date.now(); e.act.retos = (e.act.retos || 0) + 1; dar({ caja: "epica", motivo: `${tr("Reto del mes")}: ${e.reto.nombre}` }); root.RexVivos?.confeti(); }
  function revisarReto(e, n) { const r = e.reto; if (!r || r.listo || r.fin || juegoAhora?.id !== r.juego) return; r.n += n; if (r.n >= r.meta) ganarReto(e); }

  /* ---------- álbum de cromos ---------- */
  function cromos() {
    const e = estado(); if (!e) return []; let nuevos = 0;
    for (const j of juegos()) if (j.progreso === "terminado") {
      if (!e.cromos[j.id]) { e.cromos[j.id] = { t: Date.now() }; nuevos++; }
      Object.assign(e.cromos[j.id], { nombre: j.nombre, min: j.minutos_jugados || 0 });
    }
    const r = e.reto; if (r && r.fin && !r.listo && e.cromos[r.juego]?.t >= Date.parse(r.mes + "-01")) ganarReto(e);
    if (nuevos) { dar({ huellas: Math.min(200, nuevos * 40), motivo: nuevos > 1 ? `${nuevos} ${tr("cromos nuevos")}` : tr("Cromo nuevo en tu álbum") }); con?.revisarLogros?.(); }
    return Object.entries(e.cromos).map(([id, c]) => ({ id, ...c, juego: juegos().find(j => j.id === id) || null })).sort((a, b) => b.t - a.t);
  }

  /* ---------- cajas ---------- */
  const tiene = id => !!perfil()?.premios?.tengo?.[id];
  const tieneMascota = k => !OBJETOS["m." + k] || tiene("m." + k); // las 16 de siempre son libres
  const sorteo = tabla => { let x = Math.random() * 100; for (const r of ORDEN) if ((x -= tabla[r]) < 0) return r; return "comun"; };
  function comprar() { const e = estado(); if (!e || e.h < PRECIO) return false; e.h -= PRECIO; e.cajas.comun++; cambio(); return true; }
  /** Abre una caja. Nunca sale algo repetido mientras falte algo por ganar. Devuelve { objeto } o { huellas }. */
  function abrir(tipo) {
    const e = estado(); if (!e || !(e.cajas[tipo] > 0)) return null;
    e.cajas[tipo]--; e.abiertas++;
    let r = sorteo(CAJAS[tipo].prob); if (e.sinEpico >= 9 && ORDEN.indexOf(r) < 2) r = "epico"; // a la décima sale algo épico
    const libres = Object.values(OBJETOS).filter(o => o.caja && !e.tengo[o.id]);
    let l = libres.filter(o => o.rareza === r); if (e.abiertas === 1) l = libres.filter(o => o.tipo === "mascota" && o.rareza === "raro"); // la primera siempre trae mascota
    if (!l.length) for (const d of [1, -1, 2, -2, 3, -3]) { const s = ORDEN[ORDEN.indexOf(r) + d]; l = s ? libres.filter(o => o.rareza === s) : []; if (l.length) break; }
    e.sinEpico = l.length && ORDEN.indexOf(l[0].rareza) >= 2 ? 0 : e.sinEpico + 1;
    if (!l.length) { e.h += 60; con?.revisarLogros?.(); cambio(); return { huellas: 60 }; }
    const o = l[Math.floor(Math.random() * l.length)]; e.tengo[o.id] = Date.now();
    if (o.tipo === "mascota") sincronizar(); con?.revisarLogros?.(); cambio(); return { objeto: o };
  }

  /* ---------- colores ---------- */
  const rgb = h => { const m = /^#([0-9a-f]{6})$/i.exec(h || ""), n = m ? parseInt(m[1], 16) : 0; return m ? [n >> 16, n >> 8 & 255, n & 255] : null; };
  const mezcla = (a, b, t) => "#" + rgb(a).map((v, i) => Math.round(v + (rgb(b)[i] - v) * t).toString(16).padStart(2, "0")).join("");
  /** Colores de una mascota con su pintura. base = colores de fábrica; propio = false deja los de fábrica. */
  function colores(k, base) {
    const pt = perfil()?.premios?.pintura?.[k]; if (!pt) return {};
    const b = BRILLOS[pt.brillo], sale = {};
    if (b) for (const c in base) { const v = rgb(base[c]); if (!v) continue; const l = (v[0] * .3 + v[1] * .59 + v[2] * .11) / 255; sale[c] = l < .5 ? mezcla(b[1], b[2], l * 2) : mezcla(b[2], b[3], l * 2 - 1); }
    for (const c in pt.c || {}) if (c in base && rgb(pt.c[c])) sale[c] = pt.c[c];
    return sale;
  }
  function pintar(k, x) { const e = estado(); if (!e) return; if (x) e.pintura[k] = x; else delete e.pintura[k]; e.act.pintar = (e.act.pintar || 0) + 1; con?.mochi?.()?.actualizarTema(); con?.revisarLogros?.(); cambio(); }

  /* ---------- logros ---------- */
  // [id, nombre, qué hacer, nivel, meta, cuánto llevas, clase]. Los 9 primeros ids son los de siempre.
  const A = k => p => p.premios?.act?.[k] || 0, S = k => p => p.stats[k] || 0, cuenta = f => p => Object.keys(p.premios?.tengo || {}).filter(id => OBJETOS[id] && f(OBJETOS[id])).length;
  const NIVEL = { bronce: ["Bronce", { huellas: 25 }], plata: ["Plata", { caja: "comun" }], oro: ["Oro", { caja: "rara" }], diamante: ["Diamante", { caja: "epica" }] };
  const LOGROS = [
    ["primer_juego", "Primer juego", "Abre un juego desde REX", "bronce", 1, S("juegos"), "jugar"], ["coleccion", "Coleccionista", "Abre juegos 10 veces", "bronce", 10, S("juegos"), "jugar"],
    ["maraton", "Maratón", "Juega 10 horas", "plata", 600, S("minutos"), "jugar"], ["leyenda", "Leyenda del sofá", "Juega 50 horas", "oro", 3000, S("minutos"), "jugar"], ["eterno", "Modo eterno", "Juega 200 horas", "diamante", 12000, S("minutos"), "jugar"],
    ["trasnocho", "Trasnochador", "Juega 3 horas después de medianoche", "plata", 180, A("minNoche"), "jugar"], ["rpg", "Héroe de RPG", "Juega 10 horas de RPG", "plata", 600, A("minRpg"), "jugar"], ["novela", "Devoralibros", "Juega 10 horas de novelas visuales", "plata", 600, A("minNovela"), "jugar"],
    ["fin1", "Créditos finales", "Termina un juego", "plata", 1, p => Object.keys(p.premios?.cromos || {}).length, "jugar"], ["fin5", "Repisa llena", "Termina 5 juegos", "oro", 5, p => Object.keys(p.premios?.cromos || {}).length, "jugar"], ["fin15", "Completista", "Termina 15 juegos", "diamante", 15, p => Object.keys(p.premios?.cromos || {}).length, "jugar"],
    ["emu_ps1", "Clásico de PS1", "Juega 10 minutos en PS1", "bronce", 10, A("emu-ps1"), "jugar"], ["emu_psp", "Portátil", "Juega 10 minutos en PSP", "bronce", 10, A("emu-psp"), "jugar"], ["emu_ps2", "La más vendida", "Juega 10 minutos en PS2", "bronce", 10, A("emu-ps2"), "jugar"],
    ["emu_ps3", "Alta definición", "Juega 10 minutos en PS3", "plata", 10, A("emu-ps3"), "jugar"], ["emu_todas", "Trotamundos", "Juega 10 minutos en PS1, PSP, PS2 y PS3", "oro", 4, p => ["ps1", "psp", "ps2", "ps3"].filter(c => A("emu-" + c)(p) >= 10).length, "jugar"], ["emu_20h", "Sala de consolas", "Juega 20 horas en emuladores", "oro", 1200, p => ["ps1", "psp", "ps2", "ps3", "ps4"].reduce((n, c) => n + A("emu-" + c)(p), 0), "jugar"],
    ["traductor", "Traductor", "Termina una traducción", "bronce", 1, S("traducciones"), "traducir"], ["mil_textos", "Mil palabras", "Traduce 1.000 textos", "bronce", 1000, S("textos"), "traducir"], ["diez_mil", "Biblioteca de Babel", "Traduce 10.000 textos", "plata", 10000, S("textos"), "traducir"],
    ["cien_mil", "Políglota", "Traduce 100.000 textos", "oro", 100000, S("textos"), "traducir"], ["nocturno", "Traductor nocturno", "Termina 3 traducciones de noche", "plata", 3, A("tradNoche"), "traducir"],
    ["tramposo", "Con ventaja", "Usa un truco", "bronce", 1, S("cheats"), "trucos"], ["editor", "Mano maestra", "Edita 10 partidas", "bronce", 10, S("guardados"), "trucos"], ["cirujano", "Cirujano de partidas", "Edita 50 partidas", "oro", 50, S("guardados"), "trucos"],
    ["fiel", "De la casa", "Abre REX 30 veces", "plata", 30, p => p.sesiones || 0, "constancia"], ["racha7", "Semana perfecta", "Llega a 7 días de racha", "plata", 7, p => p.premios?.racha?.mejor || 0, "constancia"], ["racha30", "Mes de fuego", "Llega a 30 días de racha", "diamante", 30, p => p.premios?.racha?.mejor || 0, "constancia"],
    ["misiones10", "Cumplidor", "Cumple 10 misiones", "plata", 10, A("misiones"), "constancia"], ["misiones100", "Agente secreto", "Cumple 100 misiones", "oro", 100, A("misiones"), "constancia"], ["reto1", "Rescatista", "Gana un reto del mes", "oro", 1, A("retos"), "constancia"],
    ["jefe1", "Cazajefes", "Vence a un jefe de la semana", "plata", 1, A("jefes"), "mascotas"], ["jefe6", "Azote de jefes", "Vence a 6 jefes", "oro", 6, A("jefes"), "mascotas"],
    ["mimos", "Manos suaves", "Acaricia 50 veces a tu mascota", "bronce", 50, A("caricia"), "mascotas"], ["amigos", "Mejores amigos", "Consigue la casa dorada de una mascota", "oro", 1, p => Object.values(p.premios?.carino || {}).filter(x => x >= CARINO[4]).length, "mascotas"],
    ["huevo1", "¡Crac!", "Rompe un huevo", "plata", 1, p => p.premios?.huevo?.n || 0, "mascotas"], ["artista", "Artista", "Pinta una mascota a tu gusto", "bronce", 1, A("pintar"), "mascotas"], ["decorador", "Decorador", "Pon 8 cosas en una casa", "bronce", 8, p => Math.max(0, ...Object.values(p.premios?.casa || {}).map(c => c.cosas?.length || 0)), "mascotas"],
    ["mascota1", "Nueva familia", "Consigue una mascota en una caja", "bronce", 1, cuenta(o => o.tipo === "mascota"), "mascotas"], ["mascota8", "Arca de REX", "Consigue las 8 mascotas de las cajas", "diamante", 8, cuenta(o => o.tipo === "mascota"), "mascotas"],
    ["objetos20", "Casa llena", "Consigue 20 cosas en cajas", "oro", 20, cuenta(o => o.caja), "mascotas"], ["legendario", "Brilla solo", "Consigue algo legendario", "oro", 1, cuenta(o => o.rareza === "legendario"), "mascotas"],
  ].map(([id, nombre, desc, nivel, meta, lleva, clase]) => ({ id, nombre, desc, nivel, meta, lleva, clase }));
  /** Recoger el premio de un logro ya cumplido. */
  function cobrar(id) { const e = estado(), p = perfil(), l = LOGROS.find(x => x.id === id); if (!l || !p.logros[id] || e.cobrados[id]) return false; e.cobrados[id] = Date.now(); return dar({ ...NIVEL[l.nivel][1], motivo: tr(l.nombre) }); }
  const porCobrar = () => { const p = perfil(), e = estado(); return e ? LOGROS.filter(l => p.logros[l.id] && !e.cobrados[l.id]) : []; };

  /* ---------- títulos ---------- */
  const T = (id, nombre, desc, si) => ({ id, nombre, desc, si });
  const deLogro = (id, nombre) => { const l = LOGROS.find(x => x.id === id); return T(id, nombre, l.desc, p => !!p.logros[id]); };
  const TITULOS = [
    T("nuevo", "Recién llegado", "Para todos", () => true), deLogro("rpg", "Explorador de RPG"), deLogro("novela", "Lector de novelas"), deLogro("nocturno", "Traductor nocturno"), deLogro("trasnocho", "Búho"),
    deLogro("diez_mil", "Lengua de oro"), deLogro("leyenda", "Leyenda del sofá"), deLogro("eterno", "Inmortal"), deLogro("fin5", "Terminador de juegos"), deLogro("fin15", "Completista"), deLogro("cirujano", "Cirujano de partidas"),
    deLogro("racha7", "Constante"), deLogro("racha30", "Imparable"), deLogro("jefe6", "Azote de jefes"), deLogro("reto1", "Rescatista"), deLogro("amigos", "Mejor amigo"), deLogro("mascota8", "Guardián del arca"), deLogro("legendario", "Tocado por la suerte"),
  ];
  const TRIPULACION = T("tripulacion", "Primera tripulación", "Regalo de lanzamiento", p => !!p.premios?.lanzamiento?.t);
  /** ver: los objetos salen en la colección. mio: además sale el título. */
  function lanzamiento(ver, mio) {
    for (const id in DESPEGUE) if (ver) OBJETOS[id] = DESPEGUE[id]; else delete OBJETOS[id];
    const i = TITULOS.indexOf(TRIPULACION); if (mio && i < 0) TITULOS.push(TRIPULACION); if (!mio && i >= 0) TITULOS.splice(i, 1);
  }
  const titulo = (p = perfil()) => { const t = p?.premios?.titulo && TITULOS.find(x => x.id === p.premios.titulo); return t && t.si(p) ? tr(t.nombre) : ""; };

  /* ---------- las mascotas ganadas entran a las listas de REX ---------- */
  function sincronizar() {
    const cat = root.RexAjustes?.catalogo?.find(c => c.k === "masc.personaje"), sel = document.getElementById("mascotaSel");
    for (const o of Object.values(OBJETOS)) if (o.tipo === "mascota") {
      const k = o.id.slice(2), si = tiene(o.id);
      if (cat) { const i = cat.ops.findIndex(x => x[0] === k); if (si && i < 0) cat.ops.push([k, o.nombre]); if (!si && i >= 0) cat.ops.splice(i, 1); }
      if (sel) { const op = sel.querySelector(`option[value="${k}"]`); if (si && !op) sel.append(new Option("🎁 " + o.nombre, k)); if (!si && op) op.remove(); }
    }
    if (sel && [...sel.options].some(x => x.value === personaje())) sel.value = personaje();
  }
  /** Al entrar o cambiar de perfil. */
  function entrar() {
    if (!estado()) return; sincronizar(); root.RexLanzamiento?.sincronizar(); cromos();
    if (!tieneMascota(personaje())) { // otro perfil no la ha ganado: sale la que este perfil tenía elegida
      const suya = root.RexAjustes?.v?.["masc.personaje"], k = suya && tieneMascota(suya) ? suya : "gato";
      con?.ajustar?.({ "masc.personaje": k }); con?.ponerPersonaje?.(k); // el ajuste puede ser ya ese y no avisar
    }
    con?.mochi?.()?.actualizarTema(); cambio();
  }
  function conectar(op) { con = op; entrar(); }

  root.RexPremios = {
    conectar, entrar, dar, evento, registro, juegoAbierto, estado, perfil, alCambiar: f => { oyentes.add(f); return () => oyentes.delete(f); }, cambio,
    OBJETOS, RAREZA, CAJAS, PRECIO, BRILLOS, JEFES, HUEVO, CARINO, PROPIOS, LOGROS, NIVEL, TITULOS, HITOS,
    /** Para rex-perfiles.js: [id, nombre, qué hacer, ¿cumple?]. */
    logros: LOGROS.map(l => [l.id, l.nombre, l.desc, p => l.lleva(p) >= l.meta]),
    mision, racha, abrir, comprar, romperHuevo, candidatos, ponerReto, cromos, tiene, tieneMascota, nivelCarino, colores, pintar, cobrar, porCobrar, titulo, sincronizar, personaje, lanzamiento,
  };
})(typeof window !== "undefined" ? window : globalThis);
