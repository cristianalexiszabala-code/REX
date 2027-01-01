/*! REX Ajustes v2.0 · ajustes por módulos (rejilla, buscador, vista previa en vivo)
 *  const a = RexAjustes.abrir({ perfilId, fondo, alCambiar(clave, valor, todos) })   // panel a pantalla completa
 *  RexAjustes.montar(el, op)   RexAjustes.cargar(perfilId)   RexAjustes.aplicar(valores, { fondo })
 *  RexAjustes.sumarModulo({ id, grupo, nombre, icono, frase, tarjetas, arriba }) y RexAjustes.sumarAjuste(a, antesDe)
 *  dejan que otro archivo agregue lo suyo sin tocar el panel. «tarjetas» son ids de nodos que ya existen: se mueven, no se clonan.
 *  Cada ajuste se aplica al momento; se guarda en Tauri Store (ajustes.json) o, si no, en localStorage.
 */
(function (root) {
'use strict';

/* ---------- catálogo de ajustes ---------- */
const FONDOS_L = [['ojo', 'Ojo', '#b3121b,#2a0306'], ['agujero', 'Agujero negro', '#f0a35a,#120a05'], ['neon', 'Neón', '#28d3ff,#8a2bff'], ['pop', 'Pop', '#ffe14d,#ff4fa0'], ['suave', 'Suave', '#c9b6ff,#ffc4dd'], ['quasar', 'Quasar', '#9ec5ff,#1b1450'], ['galaxia', 'Galaxia', '#c7c9ff,#1a0f33'], ['aurora', 'Aurora', '#53f5a5,#0b2240'], ['oceano', 'Océano', '#3ad1ff,#04203a'], ['retro', 'Retro', '#ff4fb8,#ffb347']];
const GRUPOS = [['ver', 'Cómo se ve'], ['juegos', 'Juegos'], ['comp', 'Compañía y sonido'], ['pc', 'Tu PC'], ['rex', 'REX']];
// Cada módulo es una tarjeta de la rejilla; sus ajustes son los de A con c: id, más las «tarjetas» que ya existen en la página.
const MODULOS = [
  { id: 'colores', grupo: 'ver', nombre: 'Colores', frase: 'Paletas, color principal y letra', icono: 'M12 3s7 7 7 11a7 7 0 0 1-14 0c0-4 7-11 7-11Z M9 15a3 3 0 0 0 3 3', tarjetas: ['ajEstilo'], arriba: true },
  { id: 'apariencia', grupo: 'ver', nombre: 'Apariencia', frase: 'Texto, paneles, iconos y diseño', icono: 'M12 3a9 9 0 1 0 0 18c1 0 1.5-.7 1.5-1.5 0-.9-.7-1.2-.7-2s.7-1.5 1.5-1.5H16a5 5 0 0 0 5-5c0-4.4-4-8-9-8Z M7.5 11.5h.01 M10 7.5h.01 M15 7.5h.01', tarjetas: ['ajDiseno'] },
  { id: 'fondo', grupo: 'ver', nombre: 'Fondo animado', frase: 'Qué se ve detrás y cómo se mueve', icono: 'M3 5h18v14H3z M3 15l5-5 4 4 3-3 6 6', tarjetas: ['ajFondoActivo', 'ajFondoMas'] },
  { id: 'animaciones', grupo: 'ver', nombre: 'Animaciones', frase: 'Movimientos, entradas y efectos', icono: 'M5 12a7 7 0 0 1 14 0 M2 12h3 M19 12h3 M12 2v3 M12 12l4-4' },
  { id: 'botones', grupo: 'ver', nombre: 'Botones', frase: 'Estilo, forma y brillo', icono: 'M4 8h16v8H4z M8 12h8' },
  { id: 'inicio', grupo: 'ver', nombre: 'Pantalla de inicio', frase: 'Qué sale al abrir REX', icono: 'M3 11l9-8 9 8v10H3z M9 21v-6h6v6' },
  { id: 'juegos', grupo: 'juegos', nombre: 'Juegos y portadas', frase: 'Portadas, orden y tiempo jugado', icono: 'M6 9h12a4 4 0 0 1 0 8c-1.5 0-2.5-1-3-2H9c-.5 1-1.5 2-3 2a4 4 0 0 1 0-8Z M8 11v3 M6.5 12.5h3 M16 12h.01 M18 14h.01' },
  { id: 'traduccion', grupo: 'juegos', nombre: 'Traducción', frase: 'Idioma, servicio y avisos', icono: 'M4 5h8 M8 3v2 M10 5c0 4-3 7-6 8 M6 9c1 2 3 4 6 4 M13 21l4-10 4 10 M14.5 18h5' },
  { id: 'cheats', grupo: 'juegos', nombre: 'Cheats y mod menu', frase: 'Mod menu y copias de partidas', icono: 'M12 2l3 6 6 1-4.5 4.5L18 20l-6-3-6 3 1.5-6.5L3 9l6-1z' },
  { id: 'mascota', grupo: 'comp', nombre: 'Mascota', frase: 'Quién te acompaña y cómo', icono: 'M5 4l3 4h8l3-4v9a7 7 0 0 1-14 0Z M9.5 12h.01 M14.5 12h.01' },
  { id: 'sonido', grupo: 'comp', nombre: 'Sonido y voz', frase: 'Sonidos y la voz de REX', icono: 'M4 9h4l5-4v14l-5-4H4z M17 8a5 5 0 0 1 0 8 M19.5 5.5a9 9 0 0 1 0 13', tarjetas: ['ajVoz'] },
  { id: 'notif', grupo: 'comp', nombre: 'Notificaciones', frase: 'Cuándo y dónde salen los avisos', icono: 'M6 16V11a6 6 0 1 1 12 0v5l2 2H4z M10 21h4' },
  { id: 'rendimiento', grupo: 'pc', nombre: 'Rendimiento', frase: 'Fluidez mientras usas y juegas', icono: 'M13 2 4 14h7l-1 8 9-12h-7z', tarjetas: ['ajAdaptable'] },
  { id: 'monitor', grupo: 'pc', nombre: 'Monitoreo del PC', frase: 'Mini panel con FPS y temperaturas', icono: 'M3 4h18v12H3z M8 20h8 M12 16v4 M6 12l3-3 3 2 4-5 2 2' },
  { id: 'perfil', grupo: 'rex', nombre: 'Perfil', frase: 'Tu cuenta, perfiles e intro', icono: 'M12 12a4 4 0 1 0 0-8 4 4 0 0 0 0 8Z M4 21c1-4 4-6 8-6s7 2 8 6', tarjetas: ['ajPerfil'], arriba: true },
  { id: 'idioma', grupo: 'rex', nombre: 'Idioma y región', frase: 'Idioma, hora y temperatura', icono: 'M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18Z M3 12h18 M12 3c2.5 2.5 3.8 5.5 3.8 9s-1.3 6.5-3.8 9c-2.5-2.5-3.8-5.5-3.8-9S9.5 5.5 12 3Z' },
  { id: 'atajos', grupo: 'rex', nombre: 'Atajos', frase: 'Teclas rápidas', icono: 'M3 7h18v10H3z M7 11h.01 M11 11h.01 M15 11h.01 M8 14h8' },
  { id: 'acces', grupo: 'rex', nombre: 'Accesibilidad', frase: 'Ver, oír y moverte mejor', icono: 'M12 5a1.5 1.5 0 1 0 0-3 1.5 1.5 0 0 0 0 3Z M5 8l7 1.5L19 8 M12 9.5V14l-3 7 M12 14l3 7' },
  { id: 'datos', grupo: 'rex', nombre: 'Privacidad y datos', frase: 'Exportar, importar y limpiar', icono: 'M12 3l8 3v6c0 5-3.5 8-8 9-4.5-1-8-4-8-9V6z M9 12l2 2 4-4' },
  { id: 'avanzado', grupo: 'rex', nombre: 'Avanzado', frase: 'Windows, bandeja y carpetas', icono: 'M4 17l6-6-6-6 M12 19h8' },
  { id: 'acerca', grupo: 'rex', nombre: 'Acerca de REX', frase: 'Versión, novedades y ayuda', icono: 'M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18Z M12 11v5 M12 8h.01' }
];
// t: paletas | interruptor | deslizador | opciones (segmentado) | lista (desplegable) | color | fondos | tecla | boton | info
const A = [
  // apariencia
  { k: 'ui.modo', c: 'apariencia', t: 'opciones', e: 'Modo de REX', d: 'Cambia de un toque fondo, animaciones, desenfoque y mascota. Liviano es para equipos lentos.', def: 'equilibrado', ops: [['bonito', 'Bonito'], ['equilibrado', 'Equilibrado'], ['liviano', 'Liviano']] },
  { k: 'ui.acento', c: 'colores', t: 'color', e: 'Color principal', d: 'Botones, menú y barras. Automático usa el color del estilo.', def: 'auto', ops: ['auto', '#ff7a3d', '#ff4fa0', '#a970ff', '#3d8bff', '#28d3ff', '#3ddc84', '#ffd23d', '#ff4d4d'] },
  { k: 'ui.tema', c: 'colores', t: 'opciones', e: 'Paneles', d: 'Qué tan oscuros se ven los paneles sobre el fondo.', def: 'oscuro', ops: [['claro', 'Claros'], ['oscuro', 'Oscuros'], ['negro', 'Muy oscuros']] },
  { k: 'ui.transparencia', c: 'apariencia', t: 'deslizador', e: 'Transparencia de paneles', d: 'Cuánto se ve el fondo a través de los paneles.', def: 45, min: 0, max: 90, paso: 5, u: '%' },
  { k: 'ui.desenfoque', c: 'apariencia', t: 'deslizador', e: 'Desenfoque del cristal', def: 18, min: 0, max: 40, paso: 1, u: ' px' },
  { k: 'ui.esquinas', c: 'apariencia', t: 'deslizador', e: 'Esquinas redondeadas', def: 100, min: 0, max: 160, paso: 10, u: '%' },
  { k: 'ui.texto', c: 'apariencia', t: 'deslizador', e: 'Tamaño del texto', def: 100, min: 85, max: 130, paso: 5, u: '%' },
  { k: 'ui.densidad', c: 'apariencia', t: 'opciones', e: 'Densidad', d: 'Espacio entre elementos.', def: 'normal', ops: [['compacta', 'Compacta'], ['normal', 'Normal'], ['amplia', 'Amplia']] },
  { k: 'ui.fuente', c: 'apariencia', t: 'lista', e: 'Letra', def: 'sistema', ops: [['sistema', 'Segoe UI (Windows)'], ['redondeada', 'Redondeada'], ['mono', 'Monoespaciada'], ['serif', 'Con serifa'], ['pixel', 'Pixel (retro)']] },
  { k: 'ui.contraste', c: 'apariencia', t: 'interruptor', e: 'Alto contraste', d: 'Textos más blancos y bordes más marcados.', def: false },
  // fondo
  { k: 'fondo.id', c: 'fondo', t: 'fondos', e: 'Fondo', def: '', ops: [['', 'El del estilo', '#8d7bb5,#1b1230'], ...FONDOS_L] },
  { k: 'fondo.imagen', c: 'fondo', t: 'boton', e: 'Usar mi imagen, GIF o video', d: 'Pon tu propio fondo. Se mueve un poco con el ratón.', txt: 'Elegir archivo…', accion: 'fondoImagen' },
  { k: 'fondo.escritorio', c: 'fondo', t: 'boton', e: 'Ponerlo en el escritorio de Windows', d: 'Detrás de tus iconos, aunque cierres REX. Tú eliges cómo y por cuánto tiempo.', txt: 'Elegir cómo…', accion: 'fondoEscritorio' },
  { k: 'fondo.soloEste', c: 'fondo', t: 'interruptor', e: 'Ajustes solo para este fondo', d: 'Si está activo, los cambios de abajo se guardan solo para el fondo actual.', def: false },
  { k: 'fondo.velocidad', c: 'fondo', t: 'deslizador', e: 'Velocidad del movimiento', def: 100, min: 25, max: 200, paso: 5, u: '%' },
  { k: 'fondo.cursor', c: 'fondo', t: 'deslizador', e: 'Reacción al cursor', d: 'Cuánto sigue el fondo al ratón.', def: 100, min: 0, max: 150, paso: 5, u: '%', vis: 1 },
  { k: 'fondo.deriva', c: 'fondo', t: 'interruptor', e: 'Movimiento cuando no tocas nada', d: 'La cámara se mece despacio para que el fondo siga vivo.', def: true, vis: 1 },
  { k: 'fondo.ondaClic', c: 'fondo', t: 'deslizador', e: 'Onda de luz al hacer clic', def: 100, min: 0, max: 200, paso: 10, u: '%', vis: 1 },
  { k: 'fondo.luzCursor', c: 'fondo', t: 'deslizador', e: 'Luz bajo el cursor', def: 40, min: 0, max: 150, paso: 5, u: '%', vis: 1 },
  { k: 'fondo.brillo', c: 'fondo', t: 'deslizador', e: 'Brillo', def: 100, min: 40, max: 160, paso: 5, u: '%', vis: 1 },
  { k: 'fondo.contraste', c: 'fondo', t: 'deslizador', e: 'Contraste', def: 100, min: 60, max: 150, paso: 5, u: '%', vis: 1 },
  { k: 'fondo.saturacion', c: 'fondo', t: 'deslizador', e: 'Saturación', d: '0 % lo deja en blanco y negro.', def: 100, min: 0, max: 200, paso: 5, u: '%', vis: 1 },
  { k: 'fondo.tono', c: 'fondo', t: 'deslizador', e: 'Tono de color', d: 'Gira todos los colores del fondo.', def: 0, min: -180, max: 180, paso: 5, u: '°', vis: 1 },
  { k: 'fondo.vineta', c: 'fondo', t: 'deslizador', e: 'Viñeta (bordes oscuros)', def: 12, min: 0, max: 80, paso: 2, u: '%', vis: 1 },
  { k: 'fondo.grano', c: 'fondo', t: 'deslizador', e: 'Grano de película', def: 100, min: 0, max: 400, paso: 25, u: '%', vis: 1 },
  { k: 'fondo.fundido', c: 'fondo', t: 'deslizador', e: 'Fundido al cambiar de fondo', def: 700, min: 0, max: 2000, paso: 100, u: ' ms' },
  { k: 'fondo.porJuego', c: 'fondo', t: 'interruptor', e: 'Fondo según el juego', d: 'Al elegir un juego, REX pone un fondo que combine con él.', def: false },
  { k: 'fondo.oscurecer', c: 'fondo', t: 'deslizador', e: 'Oscurecer detrás de los menús', d: 'Ayuda a leer mejor sobre fondos muy brillantes.', def: 0, min: 0, max: 70, paso: 5, u: '%' },
  // animaciones
  { k: 'anim.activas', c: 'animaciones', t: 'interruptor', e: 'Animaciones', d: 'Apágalas para que todo cambie al instante.', def: true },
  { k: 'anim.velocidad', c: 'animaciones', t: 'deslizador', e: 'Velocidad de las animaciones', def: 100, min: 50, max: 200, paso: 10, u: '%' },
  { k: 'anim.fisica', c: 'animaciones', t: 'opciones', e: 'Física de los movimientos', d: 'Suave flota más; Viva rebota más.', def: 'normal', ops: [['suave', 'Suave'], ['normal', 'Normal'], ['viva', 'Viva']] },
  { k: 'anim.transicion', c: 'animaciones', t: 'opciones', e: 'Cambio entre pantallas', def: 'deslizar', ops: [['deslizar', 'Deslizar'], ['fundido', 'Fundido'], ['zoom', 'Zoom'], ['ninguna', 'Ninguna']] },
  { k: 'anim.entrada', c: 'animaciones', t: 'interruptor', e: 'Entrada en cascada', d: 'Los elementos aparecen uno tras otro.', def: true },
  { k: 'anim.inclinacion', c: 'animaciones', t: 'deslizador', e: 'Inclinación 3D de las portadas', def: 100, min: 0, max: 200, paso: 10, u: '%' },
  { k: 'anim.reflejo', c: 'animaciones', t: 'interruptor', e: 'Reflejo de luz en las tarjetas', def: true },
  { k: 'anim.magnetico', c: 'animaciones', t: 'deslizador', e: 'Botones magnéticos', d: 'Cuánto persigue el botón principal al cursor.', def: 100, min: 0, max: 200, paso: 10, u: '%' },
  { k: 'anim.onda', c: 'animaciones', t: 'interruptor', e: 'Onda al pulsar botones', def: true },
  { k: 'anim.chispas', c: 'animaciones', t: 'interruptor', e: 'Chispas en la pantalla de carga', def: true },
  { k: 'anim.intro', c: 'animaciones', t: 'opciones', e: 'Intro de bienvenida', def: 'completa', ops: [['completa', 'Completa'], ['corta', 'Corta'], ['nunca', 'No mostrar']] },
  { k: 'anim.arranque', c: 'animaciones', t: 'opciones', e: 'Al abrir REX', d: 'Directo entra sin pantalla de carga, saludo ni sonido.', def: 'normal', ops: [['normal', 'Normal'], ['directo', 'Directo']] },
  { k: 'anim.introSalida', c: 'animaciones', t: 'opciones', e: 'Cómo se va el saludo', d: 'La pantalla negra se hunde, se disuelve o se abre como un portal hacia el Inicio.', def: 'hundir', ops: [['hundir', 'Se hunde'], ['disolver', 'Se disuelve'], ['portal', 'Portal']] },
  { k: 'anim.reducir', c: 'animaciones', t: 'opciones', e: 'Reducir movimiento', d: 'Sistema sigue lo que tengas en Windows.', def: 'sistema', ops: [['sistema', 'Sistema'], ['si', 'Sí'], ['no', 'No']] },
  // botones
  { k: 'bt.estilo', c: 'botones', t: 'opciones', e: 'Estilo de botones', d: 'Pruébalos en la vista previa de abajo.', def: 'brillo', ops: [['brillo', 'Brillo'], ['cristal', 'Cristal'], ['neon', 'Neón'], ['plano', 'Plano']] },
  { k: 'bt.borde', c: 'botones', t: 'interruptor', e: 'Borde de luz que gira', d: 'En el botón principal.', def: true },
  { k: 'bt.destello', c: 'botones', t: 'interruptor', e: 'Destello al pasar el cursor', def: true },
  { k: 'bt.resplandor', c: 'botones', t: 'deslizador', e: 'Resplandor', def: 100, min: 0, max: 200, paso: 10, u: '%' },
  { k: 'bt.forma', c: 'botones', t: 'opciones', e: 'Forma', def: 'redondeada', ops: [['recta', 'Recta'], ['redondeada', 'Redondeada'], ['pastilla', 'Pastilla']] },
  { k: 'bt.vista', c: 'botones', t: 'info', e: 'Vista previa', html: '<div class="rxa-demo"><button class="rxi-b p rxb">Seguir jugando</button><button class="rxi-b rxb">Traducir</button><button class="rxi-b rxb" data-rxb-carga>Probar carga</button></div>' },
  // rendimiento
  { k: 'rend.calidad', c: 'rendimiento', t: 'opciones', e: 'Calidad del fondo', d: 'Automática se ajusta sola para ir fluida.', def: 'auto', ops: [['auto', 'Auto'], ['baja', 'Baja'], ['media', 'Media'], ['alta', 'Alta'], ['ultra', '4K']] },
  { k: 'rend.fps', c: 'rendimiento', t: 'opciones', e: 'FPS máximos', def: 60, ops: [[30, '30'], [60, '60'], [120, '120'], [144, '144']] },
  { k: 'rend.fpsSinFoco', c: 'rendimiento', t: 'opciones', e: 'FPS con REX en segundo plano', def: 15, ops: [[0, 'Pausa'], [15, '15'], [30, '30'], [60, '60']] },
  { k: 'rend.modoJuego', c: 'rendimiento', t: 'opciones', e: 'Mientras juegas', d: 'Deja la GPU libre para el juego.', def: 'pausar', ops: [['pausar', 'Pausar fondo'], ['lento', 'Fondo lento'], ['nada', 'No cambiar']] },
  { k: 'rend.quieto', c: 'rendimiento', t: 'interruptor', e: 'Fondo quieto', d: 'Deja una imagen fija del mismo fondo: casi no gasta GPU.', def: false },
  { k: 'rend.autoBajar', c: 'rendimiento', t: 'interruptor', e: 'Bajar efectos si REX va lento', d: 'Quita desenfoques y sombras hasta que cierres REX, y te avisa.', def: true },
  { k: 'rend.verFps', c: 'rendimiento', t: 'interruptor', e: 'Mostrar contador de FPS', def: false },
  { k: 'rend.aceleracion', c: 'rendimiento', t: 'interruptor', e: 'Aceleración por GPU en menús', d: 'Desenfoques y sombras con la tarjeta gráfica.', def: true },
  // sonido y voz
  { k: 'son.activos', c: 'sonido', t: 'interruptor', e: 'Sonidos de la interfaz', def: true },
  { k: 'son.volumen', c: 'sonido', t: 'deslizador', e: 'Volumen de sonidos', def: 70, min: 0, max: 100, paso: 5, u: '%' },
  { k: 'son.hover', c: 'sonido', t: 'interruptor', e: 'Sonido al pasar el cursor', def: false },
  { k: 'voz.activa', c: 'sonido', t: 'interruptor', e: 'Voz de REX', def: true },
  { k: 'voz.motor', c: 'sonido', t: 'lista', e: 'Motor de voz', def: 'kokoro', ops: [['kokoro', 'Kokoro (oficial, sin internet)'], ['windows', 'Voces de Windows'], ['piper', 'Piper (sin internet)'], ['azure', 'Acento de tu país (con internet)']] },
  { k: 'voz.volumen', c: 'sonido', t: 'deslizador', e: 'Volumen de la voz', def: 90, min: 0, max: 100, paso: 5, u: '%' },
  { k: 'voz.velocidad', c: 'sonido', t: 'deslizador', e: 'Velocidad de la voz', def: 95, min: 60, max: 150, paso: 5, u: '%' },
  { k: 'voz.avisos', c: 'sonido', t: 'interruptor', e: 'Avisos con voz', d: 'REX dice en voz alta cuando termina una traducción o un parche.', def: true },
  { k: 'voz.pais', c: 'sonido', t: 'interruptor', e: 'Hablar como en mi país', def: true },
  // juegos y portadas
  { k: 'jg.portadaPropia', c: 'juegos', t: 'info', e: 'Imagen propia para un juego', html: '<p class="rxa-nota">Abre un juego en Juegos y pulsa «🖼 Imágenes» para cambiar su portada, fondo y logo.</p>' },
  { k: 'jg.arteInternet', c: 'juegos', t: 'interruptor', e: 'Buscar imágenes en internet', d: 'Si el juego no las trae, REX las busca en Steam y VNDB. Solo se manda el nombre del juego.', def: true },
  { k: 'jg.forma', c: 'juegos', t: 'opciones', e: 'Forma de las portadas', def: 'vertical', ops: [['vertical', 'Vertical'], ['horizontal', 'Horizontal'], ['cuadrada', 'Cuadrada']] },
  { k: 'jg.tamano', c: 'juegos', t: 'deslizador', e: 'Tamaño de las portadas', def: 100, min: 70, max: 150, paso: 10, u: '%' },
  { k: 'jg.orden', c: 'juegos', t: 'lista', e: 'Ordenar biblioteca por', def: 'reciente', ops: [['reciente', 'Jugado recientemente'], ['nombre', 'Nombre'], ['motor', 'Motor'], ['tiempo', 'Más jugados']] },
  { k: 'jg.verTiempo', c: 'juegos', t: 'interruptor', e: 'Mostrar tiempo jugado', def: true },
  { k: 'jg.minimizar', c: 'juegos', t: 'interruptor', e: 'Minimizar REX al jugar', d: 'Deja más memoria y pantalla al juego.', def: false },
  ...(/Windows/i.test(navigator.userAgent) ? [{ k: 'jg.ventana', c: 'juegos', t: 'opciones', e: 'Ventana de los juegos', d: 'Cómo se ven al abrirlos. Cada juego puede tener la suya en Rendimiento. Mientras juegas, Ctrl+Alt+Enter quita y pone la pantalla completa.', def: 'normal', ops: [['normal', 'Como venga'], ['centro', 'Centrada'], ['llena', 'Pantalla completa'], ['estirada', 'Estirada']] }] : []),
  { k: 'jg.verMotor', c: 'juegos', t: 'interruptor', e: 'Mostrar el motor en la portada', def: true },
  { k: 'jg.acelerador', c: 'juegos', t: 'interruptor', e: 'Acelerador al Máximo en juegos nuevos', d: 'Los juegos que agregues empiezan con el perfil Máximo.', def: false },
  // traducción
  { k: 'tr.idioma', c: 'traduccion', t: 'lista', e: 'Traducir al', def: 'es', ops: [['es', 'Español'], ['en', 'Inglés'], ['pt', 'Portugués'], ['fr', 'Francés'], ['de', 'Alemán'], ['it', 'Italiano'], ['ru', 'Ruso'], ['uk', 'Ucraniano'], ['pl', 'Polaco'], ['nl', 'Neerlandés'], ['tr', 'Turco'], ['ar', 'Árabe'], ['id', 'Indonesio'], ['vi', 'Vietnamita'], ['th', 'Tailandés'], ['ja', 'Japonés'], ['ko', 'Coreano'], ['zh-Hans', 'Chino simplificado'], ['zh-Hant', 'Chino tradicional']] },
  // Sin «def»: su valor de verdad es el de la pantalla Traducir.
  { k: 'tr.proveedor', c: 'traduccion', t: 'lista', e: 'Servicio de traducción', d: 'El mismo de la pantalla Traducir.', ops: [['ollama', 'Ollama (local)'], ['gemini', 'Gemini'], ['groq', 'Groq'], ['azure', 'Azure'], ['deepl', 'DeepL'], ['mistral', 'Mistral'], ['cerebras', 'Cerebras'], ['openrouter', 'OpenRouter'], ['google', 'Google'], ['libre', 'LibreTranslate'], ['local', 'Sin IA']] },
  { k: 'tr.lote', c: 'traduccion', t: 'deslizador', e: 'Líneas por lote', d: 'Más = más rápido, pero la IA se equivoca más.', min: 4, max: 150, paso: 1, u: '' },
  { k: 'tr.avisar', c: 'traduccion', t: 'interruptor', e: 'Avisar al terminar', def: true },
  // mascota
  { k: 'masc.activa', c: 'mascota', t: 'interruptor', e: 'Mostrar mascota', def: true },
  { k: 'masc.personaje', c: 'mascota', t: 'lista', e: 'Personaje', def: 'gato', ops: [['gato', 'Mochi (gato)'], ['chica', 'Rexi'], ['chibi', 'Nubi'], ['chad', 'Chad'], ['panico', 'Pánico'], ['sandio', 'Sandío'], ['dogo', 'Dogo'], ['popo', 'Popo'], ['banano', 'Bananín'], ['capi', 'Capi'], ['moai', 'Moái'], ['pato', 'Cuac'], ['tibu', 'Tibu'], ['huesos', 'Huesos'], ['alza', 'Don Alza'], ['dino', 'Rexito']] },
  { k: 'masc.estilo', c: 'mascota', t: 'opciones', e: 'Estilo de la mascota', d: 'En 2D o en pixel art. También cambia su casita. El clásico es el dibujo pixel de las 6 primeras.', def: 'hd', muestra: true, ops: [['hd', '2D'], ['pixelhd', 'Pixel art'], ['pixel', 'Pixel clásico']] },
  { k: 'masc.tamano', c: 'mascota', t: 'deslizador', e: 'Tamaño', def: 3, min: 2, max: 5, paso: 1, u: '×' },
  { k: 'masc.consejos', c: 'mascota', t: 'deslizador', e: 'Consejos cada', def: 240, min: 60, max: 900, paso: 30, u: ' s' },
  { k: 'masc.reacciones', c: 'mascota', t: 'interruptor', e: 'Reaccionar a lo que pasa', d: 'Celebra, se preocupa si algo falla y te saluda al volver de un juego.', def: true },
  { k: 'masc.apartarse', c: 'mascota', t: 'interruptor', e: 'Apartarse de los botones', d: 'Si tapa un botón, camina a otro lado o se vuelve transparente.', def: true },
  { k: 'masc.fisica', c: 'mascota', t: 'interruptor', e: 'Física al arrastrarla', def: true },
  // atajos
  { k: 'at.paleta', c: 'atajos', t: 'tecla', e: 'Buscar comandos', def: 'Ctrl+K' },
  { k: 'at.modMenu', c: 'atajos', t: 'tecla', e: 'Abrir mod menu en el juego', d: 'F7 también lo abre siempre.', def: 'Insert' },
  { k: 'at.ajustes', c: 'atajos', t: 'tecla', e: 'Abrir ajustes', def: 'Ctrl+,' },
  { k: 'at.fondo', c: 'atajos', t: 'tecla', e: 'Ver solo el fondo', def: 'F9' },
  { k: 'at.perfil', c: 'atajos', t: 'tecla', e: 'Cambiar de perfil', def: 'Ctrl+Shift+P' },
  // datos
  { k: 'ini.preguntas', c: 'apariencia', t: 'boton', e: 'Preguntas del inicio', d: 'Mascota, 2D o pixel art, diseño, idioma de tus juegos y sonidos, de una vez.', txt: 'Hacer las preguntas', accion: 'preguntas' },
  { k: 'ini.tutorial', c: 'apariencia', t: 'boton', e: 'Tutorial de REX', d: 'Un minuto para conocer lo mejor de REX.', txt: 'Ver el tutorial', accion: 'tutorial' },
  { k: 'dt.exportar', c: 'datos', t: 'boton', e: 'Exportar ajustes', d: 'Guarda tus ajustes en un archivo para pasarlos a otro PC.', txt: 'Exportar', accion: 'exportar' },
  { k: 'dt.importar', c: 'datos', t: 'boton', e: 'Importar ajustes', txt: 'Importar…', accion: 'importar' },
  { k: 'dt.restablecer', c: 'datos', t: 'boton', e: 'Restablecer todos los ajustes', d: 'No borra tu perfil, tus juegos ni tus traducciones.', txt: 'Restablecer…', accion: 'restablecer', peligro: true },
  { k: 'dt.estadisticas', c: 'datos', t: 'interruptor', e: 'Contar logros y totales', d: 'Solo en este PC. Nada sale de tu computador.', def: true },

  // idioma y región
  { k: 'idioma.app', c: 'idioma', t: 'lista', e: 'Idioma de REX', d: 'Menús, avisos y textos de la app. La primera vez en cada idioma REX baja su traductor local (sin claves); después funciona sin internet.', def: 'es', ops: [['es', 'Español'], ['en', 'English'], ['pt', 'Português'], ['fr', 'Français'], ['de', 'Deutsch'], ['it', 'Italiano'], ['ja', '日本語'], ['ko', '한국어'], ['zh', '中文']] },
  { k: 'idioma.hora', c: 'idioma', t: 'opciones', e: 'Formato de hora', def: '12', ops: [['12', '3:45 p. m.'], ['24', '15:45']] },
  { k: 'idioma.temperatura', c: 'idioma', t: 'opciones', e: 'Temperatura', d: 'En la pantalla Mi PC.', def: 'c', ops: [['c', '°C'], ['f', '°F']] },
  // apariencia (más)
  { k: 'ui.sombras', c: 'apariencia', t: 'deslizador', e: 'Sombras', d: 'Profundidad de las tarjetas y ventanas.', def: 100, min: 0, max: 200, paso: 10, u: '%' },
  { k: 'ui.bordes', c: 'apariencia', t: 'deslizador', e: 'Bordes de los paneles', def: 100, min: 0, max: 250, paso: 10, u: '%' },
  { k: 'ui.iconos', c: 'apariencia', t: 'opciones', e: 'Estilo de iconos', def: 'linea', ops: [['linea', 'Línea'], ['relleno', 'Relleno'], ['duotono', 'Dos tonos']] },
  { k: 'ui.reloj', c: 'apariencia', t: 'interruptor', e: 'Reloj en la barra de arriba', def: false },
  { k: 'ui.avatar', c: 'apariencia', t: 'opciones', e: 'Forma del avatar', def: 'circulo', ops: [['circulo', 'Círculo'], ['cuadrado', 'Cuadrado'], ['hexagono', 'Hexágono']] },
  { k: 'ui.desplazamiento', c: 'apariencia', t: 'interruptor', e: 'Desplazamiento suave', def: true },
  { k: 'ui.barraDesplazamiento', c: 'apariencia', t: 'opciones', e: 'Barras de desplazamiento', def: 'finas', ops: [['finas', 'Finas'], ['normales', 'Normales'], ['ocultas', 'Ocultas']] },
  // fondo (más)
  { k: 'fondo.horario', c: 'fondo', t: 'interruptor', e: 'Cambiar el fondo según la hora', d: 'Océano de día y Galaxia de noche.', def: false },
  { k: 'fondo.porPantalla', c: 'fondo', t: 'interruptor', e: 'Un fondo distinto en cada pantalla', d: 'Inicio, biblioteca, cheats y traducciones con su propio fondo.', def: false },
  { k: 'fondo.desenfoqueMenus', c: 'fondo', t: 'deslizador', e: 'Desenfocar el fondo al abrir menús', def: 0, min: 0, max: 20, paso: 1, u: ' px' },
  // animaciones (más)
  { k: 'anim.hover', c: 'animaciones', t: 'opciones', e: 'Efecto al pasar el cursor', def: 'levantar', ops: [['levantar', 'Levantar'], ['brillar', 'Brillar'], ['crecer', 'Crecer'], ['nada', 'Nada']] },
  { k: 'anim.cursorEstela', c: 'animaciones', t: 'interruptor', e: 'Estela de luz detrás del cursor', def: false },
  { k: 'anim.confeti', c: 'animaciones', t: 'interruptor', e: 'Confeti al terminar una traducción o un logro', def: true },
  // inicio
  { k: 'ini.abrirEn', c: 'inicio', t: 'opciones', e: 'Al abrir REX, ir a', def: 'inicio', ops: [['inicio', 'Inicio'], ['biblioteca', 'Juegos'], ['ultimo', 'Último juego'], ['donde', 'Donde lo dejé']] },
  { k: 'ini.reloj', c: 'inicio', t: 'interruptor', e: 'Mostrar reloj en Inicio', def: true },
  { k: 'ini.saludo', c: 'inicio', t: 'interruptor', e: 'Saludo según la hora', d: '"Buenos días", "Buenas tardes"…', def: true },
  { k: 'ini.seguir', c: 'inicio', t: 'interruptor', e: 'Tarjeta "Seguir jugando"', def: true },
  { k: 'ini.recientes', c: 'inicio', t: 'deslizador', e: 'Juegos recientes que se muestran', def: 8, min: 0, max: 20, paso: 1, u: '' },
  { k: 'ini.paraTi', c: 'inicio', t: 'interruptor', e: 'Fila «Para ti»', d: 'Lo que puedes hacer ahora con tus juegos.', def: true },
  { k: 'ini.estadisticas', c: 'inicio', t: 'interruptor', e: 'Resumen de la semana', d: 'Horas jugadas y textos traducidos. Sale cuando hay algo que contar.', def: true },
  { k: 'ini.banner', c: 'inicio', t: 'interruptor', e: 'Banner del juego detrás de "Seguir jugando"', def: true },
  // monitoreo
  { k: 'mon.intervalo', c: 'monitor', t: 'opciones', e: 'Actualizar cada', def: 1, ops: [[0.5, '0,5 s'], [1, '1 s'], [2, '2 s'], [5, '5 s']] },
  { k: 'mon.overlay', c: 'monitor', t: 'interruptor', e: 'Mini panel encima del juego', d: 'FPS, CPU, GPU y más mientras juegas, como el de Steam. Es una ventanita nativa (sin navegador): casi no gasta. En pantalla completa exclusiva no se ve: usa «ventana sin bordes».', def: false },
  { k: 'mon.posicion', c: 'monitor', t: 'opciones', e: 'Dónde va el mini panel', d: 'Esquinas, arriba o abajo al centro, o en un lado (en columna).', def: 'si', ops: [['si', '↖'], ['sc', '↑'], ['sd', '↗'], ['ci', '←'], ['cd', '→'], ['ii', '↙'], ['ic', '↓'], ['id', '↘']] },
  { k: 'mon.tamano', c: 'monitor', t: 'opciones', e: 'Tamaño del mini panel', def: 1, ops: [[0.85, 'Pequeño'], [1, 'Normal'], [1.3, 'Grande']] },
  { k: 'mon.opacidad', c: 'monitor', t: 'deslizador', e: 'Opacidad del mini panel', def: 85, min: 30, max: 100, paso: 5, u: '%' },
  { k: 'mon.verFps', c: 'monitor', t: 'interruptor', e: 'Ver FPS', d: 'Cuadros por segundo reales, con PresentMon de Intel (gratis, 1 MB). Se baja de GitHub la primera vez y se comprueba su huella.', def: true },
  { k: 'mon.verGen', c: 'monitor', t: 'interruptor', e: 'Ver cuadros generados (frame generation)', d: 'AMD AFMF e Intel XeSS-FG. Con DLSS-FG o Lossless Scaling ya van sumados en los FPS.', def: true },
  { k: 'mon.verBajo', c: 'monitor', t: 'interruptor', e: 'Ver «1 % bajo»', d: 'Los FPS de los momentos más lentos: si es mucho menor que los FPS, el juego da tirones.', def: false },
  { k: 'mon.verMs', c: 'monitor', t: 'interruptor', e: 'Ver tiempo por cuadro (ms)', def: false },
  { k: 'mon.verCpu', c: 'monitor', t: 'interruptor', e: 'Ver uso del CPU', def: true },
  { k: 'mon.verGpu', c: 'monitor', t: 'interruptor', e: 'Ver uso de la GPU', def: true },
  { k: 'mon.verTemp', c: 'monitor', t: 'interruptor', e: 'Ver temperaturas', d: 'La de la GPU la da Windows. La del CPU solo si el equipo la comparte sin administrador; en muchos portátiles no se ve.', def: true },
  { k: 'mon.verRam', c: 'monitor', t: 'interruptor', e: 'Ver RAM', def: true },
  { k: 'mon.verVram', c: 'monitor', t: 'interruptor', e: 'Ver memoria de la GPU (VRAM)', def: false },
  { k: 'mon.verBat', c: 'monitor', t: 'interruptor', e: 'Ver batería', def: false },
  { k: 'mon.fpsPermiso', c: 'monitor', t: 'boton', e: 'Permiso para medir FPS', d: 'Windows solo deja medir FPS a administradores o al grupo «Usuarios del registro de rendimiento». Esto te añade a ese grupo: pide permiso una vez y luego hay que cerrar sesión y volver a entrar. Si el panel dice «sin permiso», usa esto.', txt: 'Dar permiso…', accion: 'fpsPermiso' },
  { k: 'mon.alertaTemp', c: 'monitor', t: 'deslizador', e: 'Avisar si la temperatura pasa de', def: 90, min: 60, max: 105, paso: 1, u: ' °C' },
  // notificaciones
  { k: 'not.windows', c: 'notif', t: 'interruptor', e: 'Notificaciones de Windows', d: 'Avisos en la esquina aunque REX esté minimizado.', def: true },
  { k: 'not.sonido', c: 'notif', t: 'interruptor', e: 'Sonido con cada aviso', def: true },
  { k: 'not.noMolestar', c: 'notif', t: 'interruptor', e: 'No molestar mientras juegas', d: 'Guarda los avisos y te los muestra al cerrar el juego.', def: true },
  { k: 'not.duracion', c: 'notif', t: 'deslizador', e: 'Tiempo que se ven los avisos', def: 5, min: 2, max: 15, paso: 1, u: ' s' },
  { k: 'not.posicion', c: 'notif', t: 'opciones', e: 'Dónde salen los avisos', def: 'id', ops: [['sd', 'Arriba'], ['id', 'Abajo a la derecha'], ['ic', 'Abajo al centro'], ['ii', 'Abajo a la izquierda']] },
  { k: 'not.actualizaciones', c: 'notif', t: 'interruptor', e: 'Avisar de versiones nuevas de REX', def: true },
  // cheats
  { k: 'ch.confirmar', c: 'cheats', t: 'interruptor', e: 'Confirmar antes de aplicar un cheat', def: true },
  { k: 'ch.opacidad', c: 'cheats', t: 'deslizador', e: 'Opacidad del mod menu', d: 'Más bajo deja ver el juego detrás.', def: 95, min: 40, max: 100, paso: 5, u: '%' },
  { k: 'ch.tamano', c: 'cheats', t: 'deslizador', e: 'Tamaño del mod menu', def: 100, min: 70, max: 150, paso: 10, u: '%' },
  { k: 'ch.posicion', c: 'cheats', t: 'opciones', e: 'Posición del mod menu', def: 'centro', ops: [['izq', 'Izquierda'], ['centro', 'Centro'], ['der', 'Derecha']] },
  { k: 'ch.pausa', c: 'cheats', t: 'interruptor', e: 'Pausar el juego al abrir el mod menu', d: 'En RPG Maker MV y MZ. Las novelas visuales ya esperan solas.', def: true },
  { k: 'ch.favoritos', c: 'cheats', t: 'interruptor', e: 'Mostrar primero mis cheats favoritos', d: 'Los que marcas con ★ dentro del mod menu.', def: true },
  // accesibilidad
  { k: 'acc.daltonismo', c: 'acces', t: 'lista', e: 'Ayuda para daltonismo', def: 'no', ops: [['no', 'Desactivada'], ['protanopia', 'Protanopía (rojo)'], ['deuteranopia', 'Deuteranopía (verde)'], ['tritanopia', 'Tritanopía (azul)'], ['grises', 'Escala de grises']] },
  { k: 'acc.cursor', c: 'acces', t: 'opciones', e: 'Tamaño del cursor', def: 'normal', ops: [['normal', 'Normal'], ['grande', 'Grande'], ['enorme', 'Enorme']] },
  { k: 'acc.foco', c: 'acces', t: 'interruptor', e: 'Marcar fuerte el elemento seleccionado', d: 'Útil si usas teclado o mando.', def: false },
  { k: 'acc.subtitulos', c: 'acces', t: 'interruptor', e: 'Subtítulos cuando REX habla', def: true },
  { k: 'acc.enlaces', c: 'acces', t: 'interruptor', e: 'Subrayar los enlaces', def: false },
  { k: 'acc.tooltips', c: 'acces', t: 'deslizador', e: 'Espera antes de mostrar ayudas', def: 350, min: 0, max: 1500, paso: 50, u: ' ms' },
  { k: 'acc.mando', c: 'acces', t: 'interruptor', e: 'Usar REX con mando', d: 'Cruceta para moverte, A acepta, B vuelve y LB/RB cambian de pantalla.', def: true },
  // avanzado
  { k: 'av.carpeta', c: 'avanzado', t: 'boton', e: 'Carpeta de datos de REX', txt: 'Abrir carpeta', accion: 'abrirDatos' },
  { k: 'av.arranque', c: 'avanzado', t: 'info', e: 'Cuánto tarda en abrir', d: 'Las últimas veces que abriste REX en este equipo.', html: '<p class="rxa-nota" data-rxa-arranque></p>' },
  { k: 'av.cache', c: 'avanzado', t: 'boton', e: 'Limpieza de REX', d: 'Mira cuánto ocupa lo que REX guarda y elige qué borrar.', txt: 'Ver', accion: 'limpiarCache' },
  { k: 'av.inicioWindows', c: 'avanzado', t: 'interruptor', e: 'Abrir REX al encender el PC', d: 'Puedes quitarlo aquí o en el Administrador de tareas → Inicio.', def: false },
  { k: 'av.inicioOculto', c: 'avanzado', t: 'interruptor', e: 'Empezar escondido junto al reloj', d: 'Al encender el PC, REX no abre la ventana: la pides con un clic en su icono.', def: true },
  { k: 'av.preguntarCerrar', c: 'avanzado', t: 'interruptor', e: 'Preguntar antes de cerrar REX', d: 'Si hay algo en marcha (una traducción, una descarga, un juego), pregunta siempre.', def: true },
  { k: 'av.bandeja', c: 'avanzado', t: 'interruptor', e: 'Al cerrar, dejar REX junto al reloj', d: 'Sigue funcionando en segundo plano.', def: false },
  // acerca
  { k: 'ac.version', c: 'acerca', t: 'info', e: 'Versión', html: '<p class="rxa-nota" data-rxa-version></p>' },
  { k: 'ac.novedades', c: 'acerca', t: 'boton', e: 'Novedades de esta versión', txt: 'Ver novedades', accion: 'novedades' },
  { k: 'ac.creditos', c: 'acerca', t: 'info', e: 'Fotos de los fondos', html: '<p class="rxa-nota" style="user-select:text">Cangrejo: NASA, ESA and Allison Loll/Jeff Hester (Arizona State University). Acknowledgement: Davide De Martin (ESA/Hubble) · CC BY 4.0 · reducida, color ajustado y animada.<br>Júpiter: Enhanced image by Kevin M. Gill (CC BY) based on images provided courtesy of NASA/JPL-Caltech/SwRI/MSSS · recortada, reducida y animada.<br>Montaña Mística: NASA, ESA, M. Livio and the Hubble 20th Anniversary Team (STScI) · animada.</p>' },
  { k: 'ac.problema', c: 'acerca', t: 'boton', e: 'Algo no funciona', d: 'Arma un informe para pedir ayuda, sin tu nombre ni claves. Lo ves antes y no se envía solo.', txt: 'Armar informe', accion: 'problema' },
  { k: 'ac.opinar', c: 'acerca', t: 'boton', e: 'Cuéntanos qué tal', d: 'Abre la web de REX para contar un fallo, una idea, un consejo o tu opinión. Lo que publiques ahí lo ve todo el mundo.', txt: 'Cuéntanos qué tal', accion: 'opinar' }
];
/* ---------- idiomas ---------- */
const UI_ES = { bdAbrir: 'Abrir REX', bdSalir: 'Salir de REX', bdJugar: 'Jugar {j}', bdModo: 'Modo de REX', bdCelular: 'Conexión con el celular', titulo: 'Ajustes', buscar: 'Buscar un ajuste…', restablecerSeccion: 'Restablecer sección', nada: 'No encontré ningún ajuste con ese nombre.', porDefecto: 'Volver al valor por defecto', pulsaCambiar: 'Pulsa para cambiar', pulsaCombinacion: 'Pulsa la combinación…', cerrar: 'Cerrar ajustes', cerrarEsc: 'Cerrar (Esc)', seccionRestablecida: 'Sección restablecida', exportados: 'Ajustes exportados', importados: 'Ajustes importados', noEsArchivo: 'Ese archivo no es de ajustes de REX', seguro: '¿Seguro? Pulsa otra vez', todoRestablecido: 'Todo volvió a como venía', yaSeUsa: '{t} ya se usa en "{e}"', automatico: 'Automático', otroColor: 'Otro color', version: 'Ajustes', todos: 'Todos los módulos', nAjustes: '{n} ajustes', aMano: 'A tu manera', g_ver: 'Cómo se ve', g_juegos: 'Juegos', g_comp: 'Compañía y sonido', g_pc: 'Tu PC', g_rex: 'REX' };
function dic(l) { const I = root.RexAjustesIdiomas || {}; return l === 'es' ? null : (I[l] || I.en || null); }
function U(l, k) { const d = dic(l); return (d && d._ui && d._ui[k]) || UI_ES[k]; }
function catNombre(l, id) { const d = dic(l); return (d && d._cats && d._cats[id]) || (MODULOS.find(m => m.id === id) || {}).nombre; }
function frase(l, m) { const d = dic(l); return (d && d._frases && d._frases[m.id]) || m.frase; }
function tr(a, l) { const d = dic(l), x = d && d[a.k];
  const o = { e: a.e, d: a.d, ops: a.ops, txt: a.txt, html: a.html };
  if (x) { if (x[0]) o.e = x[0]; if (x[1] != null) o.d = x[1]; if (x[2] && a.ops) o.ops = a.ops.map((op, i) => Array.isArray(op) ? [op[0], x[2][i] || op[1], ...op.slice(2)] : op); if (x[3]) o.txt = x[3]; if (x[4]) o.html = x[4]; }
  return o; }
const DEF = {}; A.forEach(a => { if ('def' in a) DEF[a.k] = a.def; });
// Modos de un toque: «Equilibrado» son los valores de fábrica de estas claves.
const M_BONITO = { 'rend.calidad': 'alta', 'rend.fps': 60, 'rend.fpsSinFoco': 15, 'rend.quieto': false, 'rend.aceleracion': true, 'ui.desenfoque': 24, 'ui.sombras': 130, 'anim.entrada': true, 'anim.chispas': true, 'anim.reflejo': true, 'anim.inclinacion': 120, 'anim.magnetico': 100, 'anim.cursorEstela': true, 'bt.borde': true, 'masc.activa': true };
const M_LIVIANO = { 'rend.calidad': 'baja', 'rend.fps': 30, 'rend.fpsSinFoco': 0, 'rend.quieto': true, 'rend.aceleracion': false, 'ui.desenfoque': 0, 'ui.sombras': 40, 'anim.entrada': false, 'anim.chispas': false, 'anim.reflejo': false, 'anim.inclinacion': 0, 'anim.magnetico': 0, 'anim.cursorEstela': false, 'bt.borde': false, 'masc.activa': false };
const MODOS = { bonito: M_BONITO, equilibrado: Object.fromEntries(Object.keys(M_BONITO).map(k => [k, DEF[k]])), liviano: M_LIVIANO };
// ¿Qué modo coincide con estos valores? '' = lo personalizaste. La mascota no cuenta: quitarla no cambia de modo.
const modoDe = v => Object.keys(MODOS).find(m => Object.keys(MODOS[m]).every(k => k === 'masc.activa' || String(v[k]) === String(MODOS[m][k]))) || '';
const VISUALES = A.filter(a => a.vis).map(a => a.k);

/* ---------- guardar y cargar ---------- */
async function store() { try { const S = root.__TAURI__ && root.__TAURI__.store; return S ? await S.load('ajustes.json', { autoSave: true }) : null; } catch (e) { return null; } }
// Leer y guardar van en fila: si dos cambios llegan a la vez, el segundo parte de lo que dejó el primero y no lo pisa.
let fila = Promise.resolve();
const enFila = f => { const r = fila.then(f); fila = r.catch(() => {}); return r; };
const cargar = perfilId => enFila(() => leer(perfilId)), guardar = (perfilId, valores) => enFila(() => escribir(perfilId, valores));
async function leer(perfilId) {
  const id = 'rex.ajustes.' + (perfilId || 'general'); let v = null;
  const s = await store(); if (s) v = await s.get(id);
  if (!v) try { v = JSON.parse(localStorage.getItem(id) || 'null'); } catch (e) { v = null; }
  // Antes estos dos se guardaban con valores que no hacían nada: que empiecen en los de fábrica.
  if (v && !('ch.pausa' in v)) { delete v['ch.opacidad']; delete v['ch.posicion']; }
  const r = Object.assign({}, DEF, v || {}, { porFondo: (v && v.porFondo) || {} });
  // Si la app trae RexIdioma (rex-idioma.js) y aquí aún no se eligió idioma, manda el de RexIdioma.
  if (root.RexIdioma && !(v && v['idioma.app'])) r['idioma.app'] = root.RexIdioma.actual || r['idioma.app'];
  root.RexAjustesClasico?.migrar(r); // lo que se guardaba en la pantalla vieja pasa una sola vez
  return r;
}
async function escribir(perfilId, valores) {
  const id = 'rex.ajustes.' + (perfilId || 'general');
  const s = await store(); if (s) { await s.set(id, valores); return; }
  try { localStorage.setItem(id, JSON.stringify(valores)); } catch (e) {}
}

/* ---------- aplicar en vivo ---------- */
const ACENTOS = { ojo: '#ff3b30', agujero: '#ff9a4d', neon: '#28d3ff', pop: '#ffd23d', suave: '#c9a8ff', quasar: '#7fb0ff', galaxia: '#b7a8ff', aurora: '#3ddc97', oceano: '#3ac8ff', retro: '#ff4fb8', imagen: '#ff9a4d' };
const FUENTES = { sistema: '"Segoe UI Variable","Segoe UI",system-ui,sans-serif', redondeada: '"Nunito","Segoe UI Variable","Segoe UI",system-ui,sans-serif', mono: '"Cascadia Code","Consolas",monospace', serif: '"Georgia","Cambria",serif', pixel: '"Press Start 2P","Cascadia Code",monospace' };
function visualesDe(v) { const o = {}; VISUALES.forEach(k => o[k] = v[k]); return o; }
function aFondo(o) {
  return { cursor: o['fondo.cursor'] / 100, deriva: !!o['fondo.deriva'], ondaClic: o['fondo.ondaClic'] / 100, luzCursor: o['fondo.luzCursor'] / 100, brillo: o['fondo.brillo'] / 100, contraste: o['fondo.contraste'] / 100, saturacion: o['fondo.saturacion'] / 100, tono: o['fondo.tono'], vineta: o['fondo.vineta'] / 100, grano: o['fondo.grano'] / 100 };
}
function aplicar(v, ctx) {
  const c = ctx || {}, h = document.documentElement, st = h.style;
  const fActual = v['fondo.id'] || (c.fondo && c.fondo.info && c.fondo.info().fondo) || '';
  const acento = v['ui.acento'] === 'auto' ? (ACENTOS[fActual] || '#ff7a3d') : v['ui.acento'];
  const rgb = (/^#([0-9a-f]{6})$/i.exec(acento) || [, 'ff7a3d'])[1].match(/../g).map(x => (x = parseInt(x, 16) / 255) <= .03928 ? x / 12.92 : ((x + .055) / 1.055) ** 2.4);
  st.setProperty('--rx-sobre', .2126 * rgb[0] + .7152 * rgb[1] + .0722 * rgb[2] > .19 ? '#0b0714' : '#fff'); // letra que se lee sobre el acento
  st.setProperty('--rx-acento', acento); st.setProperty('--j1', acento);
  st.setProperty('--j2', `color-mix(in srgb, ${acento} 55%, #ff2d78)`);
  const base = { claro: '40,32,58', oscuro: '16,11,26', negro: '4,3,8' }[v['ui.tema']] || '16,11,26';
  st.setProperty('--rx-panel', `rgba(${base},${(1 - v['ui.transparencia'] / 100).toFixed(2)})`);
  st.setProperty('--rx-blur', v['ui.desenfoque'] + 'px');
  st.setProperty('--rx-radio', v['ui.esquinas'] / 100);
  st.setProperty('--rx-texto', v['ui.texto'] / 100);
  st.setProperty('--rx-fuente', FUENTES[v['ui.fuente']] || FUENTES.sistema);
  st.setProperty('--rx-oscuro', v['fondo.oscurecer'] / 100);
  st.setProperty('--rx-vel', 100 / v['anim.velocidad']);
  st.setProperty('--rx-resplandor', v['bt.resplandor'] / 100);
  // Vidrio barato: sin desenfoque en calidad baja o sin aceleración (estilos.css, "vidrio barato").
  h.dataset.rxCalidad = v['rend.calidad']; h.dataset.rxAceleracion = v['rend.aceleracion'] ? 'si' : 'no';
  h.dataset.rxDensidad = v['ui.densidad']; h.dataset.rxBotones = v['bt.estilo']; h.dataset.rxForma = v['bt.forma'];
  h.dataset.rxBorde = v['bt.borde'] ? 'si' : 'no'; h.dataset.rxDestello = v['bt.destello'] ? 'si' : 'no';
  h.dataset.rxAnim = v['anim.activas'] ? 'si' : 'no';
  // Lo que se eligió en REX, sin mirar Windows: 'no' = quieto, 'todo' = ignora Windows, 'juegos' = Sala y Casita se mueven aunque Windows tenga apagadas sus animaciones.
  h.dataset.rxMov = !v['anim.activas'] || v['anim.reducir'] === 'si' ? 'no' : v['anim.reducir'] === 'no' ? 'todo' : 'juegos';
  h.dataset.rxContraste = v['ui.contraste'] ? 'si' : 'no';
  h.dataset.rxReflejo = v['anim.reflejo'] ? 'si' : 'no'; h.dataset.rxTransicion = v['anim.transicion'];
  st.setProperty('--rx-sombra', v['ui.sombras'] / 100); st.setProperty('--rx-borde', v['ui.bordes'] / 100);
  st.setProperty('--rx-blur-menu', v['fondo.desenfoqueMenus'] + 'px');
  st.scrollBehavior = v['ui.desplazamiento'] ? 'smooth' : 'auto';
  Object.assign(h.dataset, { rxAvatar: v['ui.avatar'], rxHover: v['anim.hover'], rxFoco: v['acc.foco'] ? 'si' : 'no', rxEnlaces: v['acc.enlaces'] ? 'si' : 'no',
    rxScroll: v['ui.barraDesplazamiento'], rxCursor: v['acc.cursor'], rxReloj: v['ui.reloj'] ? 'si' : 'no', rxHora: v['idioma.hora'], rxIconos: v['ui.iconos'] });
  api.v = v; // valores actuales: los leen integracion.js y app.js
  if (v['jg.tamano'] && v['jg.tamano'] != 100) st.setProperty('--rx-portada', v['jg.tamano'] / 100); else st.removeProperty('--rx-portada');
  h.dataset.rxMotor = v['jg.verMotor'] === false ? 'no' : 'si';
  h.lang = v['idioma.app'] || 'es';
  // Mantener sincronizado el módulo de idiomas de la app (traduce el resto de la interfaz).
  const RI = root.RexIdioma;
  if (RI && RI.actual !== h.lang) { if (RI.IDIOMAS && !RI.IDIOMAS.some(x => x[0] === h.lang)) RI.IDIOMAS.push([h.lang, h.lang, '']); RI.poner(h.lang); }
  daltonismo(v['acc.daltonismo']);
  // Bienvenida (rex-bienvenida.js): se guarda aparte para la próxima vez que abra REX, antes de cargar los ajustes.
  const bv = { duracion: v['anim.intro'] === 'corta' ? 'corta' : 'completa', salida: v['anim.introSalida'] || 'hundir', mostrar: v['anim.intro'] !== 'nunca' && v['anim.arranque'] !== 'directo', directo: v['anim.arranque'] === 'directo', chispas: v['anim.chispas'] !== false };
  if (root.RexBienvenida) Object.assign(root.RexBienvenida.config, { duracion: bv.duracion, salida: bv.salida });
  try { localStorage.setItem('rex.bienvenida', JSON.stringify(bv)); } catch (e) {}
  if (root.RexInicio && root.RexInicio.config) Object.assign(root.RexInicio.config, { saludo: !!v['ini.saludo'], seguir: !!v['ini.seguir'], recientes: +v['ini.recientes'], banner: !!v['ini.banner'] });
  const ef = root.RexEfectos; if (ef && ef.config) Object.assign(ef.config, { tipDelay: v['acc.tooltips'] });
  if (ef && ef.config) Object.assign(ef.config, {
    activo: v['anim.activas'] && v['anim.reducir'] !== 'si', ignorarSistema: v['anim.reducir'] === 'no',
    fisica: { suave: .6, normal: 1, viva: 1.6 }[v['anim.fisica']] || 1, inclinacion: v['anim.inclinacion'] / 100,
    magnetico: v['anim.magnetico'] / 100, onda: !!v['anim.onda'], entrada: !!v['anim.entrada'], velocidad: v['anim.velocidad'] / 100 });
  const f = c.fondo;
  if (f && f.ajustes) {
    if (v['fondo.id'] && f.info && f.info().fondo !== v['fondo.id'] && v['fondo.id'] !== 'imagen' && !root.RexVivos?.fondoAuto()) f.cambiar(v['fondo.id']);
    f.ajustes(Object.assign(aFondo(v), { fundido: v['fondo.fundido'] }));
    Object.keys(v.porFondo || {}).forEach(id => f.ajustes(aFondo(Object.assign({}, v, v.porFondo[id])), id));
    if (f.velocidad) f.velocidad(v['fondo.velocidad'] / 100);
    f.calidad(v['rend.calidad']); f.fps(+v['rend.fps']);
    if (f.fpsSinFoco) f.fpsSinFoco(+v['rend.fpsSinFoco'] || 1);
    if (f.quieto) f.quieto(!!v['rend.quieto']);
  }
  fpsContador(v['rend.verFps'] && f);
  root.RexColores?.aplicar(v);       // colores y esquinas de toda la app
  root.RexNavidad?.aplicar(v);       // decoración de Navidad (sus colores van después)
  root.RexAjustesClasico?.aPref(v); // texto, densidad, avisos, portadas…
}
/* filtros de color para daltonismo (matrices de simulación/corrección suaves) */
const MATRICES = { protanopia: '.567 .433 0 0 0 .558 .442 0 0 0 0 .242 .758 0 0 0 0 0 1 0', deuteranopia: '.625 .375 0 0 0 .7 .3 0 0 0 0 .3 .7 0 0 0 0 0 1 0', tritanopia: '.95 .05 0 0 0 0 .433 .567 0 0 0 .475 .525 0 0 0 0 0 1 0' };
function daltonismo(tipo) {
  const h = document.documentElement;
  if (!tipo || tipo === 'no') { h.style.filter = ''; return; }
  if (tipo === 'grises') { h.style.filter = 'grayscale(1)'; return; }
  if (!document.getElementById('rxa-dalt')) { const d = document.createElement('div'); d.id = 'rxa-dalt'; d.style.cssText = 'position:absolute;width:0;height:0;overflow:hidden';
    d.innerHTML = '<svg aria-hidden="true">' + Object.keys(MATRICES).map(k => `<filter id="rxa-${k}"><feColorMatrix type="matrix" values="${MATRICES[k]}"/></filter>`).join('') + '</svg>'; document.body.append(d); }
  h.style.filter = `url(#rxa-${tipo})`;
}
let fpsEl = 0, fpsTm = 0;
function fpsContador(f) {
  clearInterval(fpsTm); if (!f) { if (fpsEl) fpsEl.remove(); fpsEl = 0; return; }
  if (!fpsEl) { fpsEl = document.createElement('div'); fpsEl.className = 'rxa-fps'; document.body.append(fpsEl); }
  fpsTm = setInterval(() => { const i = f.info(); fpsEl.textContent = i.fps + ' FPS · ' + i.ancho + '×' + i.alto; }, 1000);
}

/* ---------- estilos ---------- */
const CSS = `
:root{--rx-acento:#ff7a3d;--rx-panel:rgba(16,11,26,.55);--rx-blur:18px;--rx-radio:1;--rx-texto:1;--rx-vel:1;--rx-resplandor:1;--rx-oscuro:0}
[data-rx-anim=no] *,[data-rx-anim=no] *::before,[data-rx-anim=no] *::after{animation-duration:0s!important;animation-delay:0s!important;transition-duration:0s!important}
.rxa{position:fixed;inset:var(--rx-barra,0) 0 0 0;z-index:80;overflow-y:auto;padding:24px clamp(14px,4vw,40px);font-family:var(--rx-fuente,"Segoe UI Variable","Segoe UI",system-ui,sans-serif);font-size:calc(15px * var(--rx-texto));color:var(--text);background:var(--bg)}
/* dentro de la página de Ajustes: colores, letra y paneles del estilo que esté puesto */
.rxa.emb{position:static;overflow:visible;padding:0;background:none;font-family:inherit;--rx-acento:var(--accent);--rx-sobre:var(--on-accent);--rx-panel:color-mix(in srgb,var(--panel) calc(var(--opacidad-panel,1) * 100%),transparent)}
.rxa *{box-sizing:border-box;min-width:0}
.rxa [hidden]{display:none!important}
.rxa-cab{display:flex;flex-wrap:wrap;align-items:center;gap:12px;margin-bottom:18px}
.rxa-cab .rxa-bt{background:var(--panel-solid)}
.rxa-cab h2{margin:0;font-size:1.35em;padding:4px 12px;border-radius:calc(12px * var(--rx-radio));background:var(--rx-panel)}
.rxa-bus{position:relative;flex:1 1 220px;margin-left:auto;max-width:420px}
.rxa-bus input{width:100%;font:inherit;color:inherit;padding:10px 12px 10px 36px;border-radius:calc(12px * var(--rx-radio));border:1px solid var(--line);background:var(--panel-solid);outline:none;transition:border-color .2s,box-shadow .2s}
.rxa-bus input:focus{border-color:var(--rx-acento);box-shadow:0 0 0 3px color-mix(in srgb,var(--rx-acento) 30%,transparent)}
.rxa-bus svg{position:absolute;left:11px;top:50%;translate:0 -50%;width:16px;opacity:.6}
.rxa-cerrar{width:34px;height:34px;border-radius:50%;border:1px solid var(--line);background:var(--panel-solid);color:inherit;cursor:pointer;display:grid;place-items:center}
.rxa-mods h4{display:table;margin:18px 0 10px;padding:3px 12px;font-size:.82em;letter-spacing:.08em;text-transform:uppercase;border-radius:999px;background:var(--panel-solid);color:var(--muted)}
.rxa-rej{display:grid;grid-template-columns:repeat(auto-fill,minmax(min(230px,100%),1fr));gap:12px}
.rxa-mod{display:grid;grid-template-columns:auto minmax(0,1fr);gap:2px 14px;align-content:start;text-align:left;padding:16px;font:inherit;color:inherit;cursor:pointer;background:var(--rx-panel);backdrop-filter:var(--blur);border:1px solid var(--line);border-radius:var(--radius);box-shadow:var(--shadow);transition:transform .25s cubic-bezier(.34,1.56,.64,1),border-color .2s}
.rxa-mod:hover,.rxa-mod:focus-visible{transform:translateY(-3px);border-color:var(--rx-acento)}
.rxa-mod>span{grid-row:span 3;width:44px;height:44px;display:grid;place-items:center;border-radius:calc(12px * var(--rx-radio));color:var(--rx-acento);background:color-mix(in srgb,var(--rx-acento) 16%,transparent)}
.rxa-mod svg{width:23px;height:23px;fill:none;stroke:currentColor;stroke-width:1.7;stroke-linecap:round;stroke-linejoin:round}
.rxa-mod b{font-size:1.05em}.rxa-mod small{color:var(--muted);font-size:.86em}.rxa-mod em{font-style:normal;font-size:.78em;color:var(--muted);margin-top:4px}
.rxa-ext>.tarjeta{margin:14px 0 0!important}
.rxa-sec{animation:rxaSube calc(.3s * var(--rx-vel)) cubic-bezier(.16,1,.3,1)}
.rxa-mods{animation:rxaSube calc(.3s * var(--rx-vel)) cubic-bezier(.16,1,.3,1)}
@keyframes rxaSube{from{opacity:0;translate:0 10px}}
body.sin-anim .rxa *{animation:none!important;transition:none!important}
.rxa-sec{max-width:900px;margin:0 auto 26px}
.rxa-sec>h3{display:table;font-size:1.2em;margin:0;padding:4px 14px;border-radius:999px;background:var(--panel-solid)}
.rxa:not(.buscando) .rxa-sec>h3{display:none}
.rxa-tarj{background:var(--rx-panel);backdrop-filter:blur(var(--rx-blur)) saturate(1.3);border:1px solid color-mix(in srgb,var(--text) 9%,transparent);border-radius:calc(20px * var(--rx-radio));margin-top:14px;overflow:hidden}
.rxa-fila{display:grid;grid-template-columns:minmax(0,1fr) auto;gap:18px;align-items:center;padding:16px 20px;border-top:1px solid color-mix(in srgb,var(--text) 6%,transparent);transition:background .2s}
.rxa-fila:first-child{border-top:0}.rxa-fila:hover{background:color-mix(in srgb,var(--text) 4%,transparent)}
.rxa-fila.ancha{grid-template-columns:1fr}
.rxa-fila.oculta{display:none}.rxa-fila.dest{animation:rxaDest 1.4s ease}
@keyframes rxaDest{0%,40%{background:color-mix(in srgb,var(--rx-acento) 22%,transparent)}}
.rxa-et{font-weight:600;display:flex;align-items:center;gap:8px}.rxa-de{opacity:.62;font-size:.88em;margin-top:3px}
.rxa-rst{border:0;background:none;color:var(--rx-acento);cursor:pointer;font:inherit;font-size:.85em;padding:2px 6px;border-radius:6px;opacity:0;pointer-events:none;transition:opacity .2s}
.rxa-fila.cambiado .rxa-rst{opacity:.9;pointer-events:auto}
/* interruptor con resorte */
.rxa-sw{position:relative;width:50px;height:28px;border-radius:999px;border:0;cursor:pointer;background:color-mix(in srgb,var(--text) 16%,transparent);transition:background .25s,box-shadow .25s;flex:none}
.rxa-sw::after{content:"";position:absolute;top:3px;left:3px;width:22px;height:22px;border-radius:50%;background:#fff;box-shadow:0 2px 6px rgba(0,0,0,.35);transition:translate .45s cubic-bezier(.34,1.56,.64,1),width .2s}
.rxa-sw:active::after{width:28px}
.rxa-sw[aria-checked=true]{background:var(--rx-acento);box-shadow:0 0 calc(16px * var(--rx-resplandor)) color-mix(in srgb,var(--rx-acento) 55%,transparent)}
.rxa-sw[aria-checked=true]::after{translate:22px 0}.rxa-sw[aria-checked=true]:active::after{translate:16px 0}
/* deslizador */
.rxa-sl{display:flex;align-items:center;gap:12px;width:min(300px,42vw)}
.rxa-sl input{flex:1;-webkit-appearance:none;appearance:none;height:6px;border-radius:999px;background:linear-gradient(90deg,var(--rx-acento) var(--p,50%),color-mix(in srgb,var(--text) 15%,transparent) var(--p,50%));outline:none;cursor:pointer}
.rxa-sl input::-webkit-slider-thumb{-webkit-appearance:none;width:20px;height:20px;border-radius:50%;background:#fff;border:0;box-shadow:0 0 0 4px color-mix(in srgb,var(--rx-acento) 35%,transparent),0 3px 8px rgba(0,0,0,.4);transition:transform .25s cubic-bezier(.34,1.56,.64,1)}
.rxa-sl input:active::-webkit-slider-thumb,.rxa-sl input:hover::-webkit-slider-thumb{transform:scale(1.2)}
.rxa-sl input:focus-visible::-webkit-slider-thumb{box-shadow:0 0 0 4px #fff}
.rxa-sl output{min-width:62px;text-align:right;font-variant-numeric:tabular-nums;font-weight:600;opacity:.9}
/* segmentado con píldora que se desliza */
.rxa-seg{position:relative;display:inline-flex;padding:4px;border-radius:calc(12px * var(--rx-radio));background:color-mix(in srgb,var(--bg) 60%,transparent);border:1px solid color-mix(in srgb,var(--text) 10%,transparent);flex-wrap:wrap}
.rxa-seg button{position:relative;z-index:1;border:0;background:none;color:inherit;font:inherit;font-size:.9em;padding:7px 13px;border-radius:calc(9px * var(--rx-radio));cursor:pointer;opacity:.7;transition:opacity .2s,color .2s}
.rxa-seg button[aria-pressed=true]{opacity:1;font-weight:600;color:var(--rx-sobre,#fff)}
.rxa-mu{display:grid;place-items:center;height:52px;margin-bottom:5px;border-radius:9px;background:#1b1230}
.rxa-seg>i{position:absolute;z-index:0;border-radius:calc(9px * var(--rx-radio));background:var(--rx-acento);box-shadow:0 3px 10px color-mix(in srgb,var(--rx-acento) 25%,transparent)}
.rxa-sel{font:inherit;color:inherit;padding:9px 34px 9px 12px;border-radius:calc(12px * var(--rx-radio));border:1px solid color-mix(in srgb,var(--text) 14%,transparent);background:color-mix(in srgb,var(--bg) 60%,transparent) url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='12' height='8'%3E%3Cpath d='M1 1l5 5 5-5' fill='none' stroke='%23999' stroke-width='1.6'/%3E%3C/svg%3E") no-repeat right 12px center;-webkit-appearance:none;appearance:none;cursor:pointer}
.rxa-sel option{background:var(--panel-solid)}
.rxa-col{display:flex;gap:8px;flex-wrap:wrap;justify-content:flex-end}
.rxa-col button{min-width:30px;width:30px;height:30px;border-radius:50%;border:2px solid transparent;cursor:pointer;background:var(--c);transition:transform .3s cubic-bezier(.34,1.56,.64,1)}
.rxa-col button:hover{transform:scale(1.15)}.rxa-col button[aria-pressed=true]{border-color:var(--text);box-shadow:0 0 0 3px var(--c,var(--rx-acento))}
.rxa-col button.auto{background:conic-gradient(#ff3b30,#ffd23d,#3ddc97,#28d3ff,#a970ff,#ff3b30);position:relative}
.rxa-col label{width:30px;height:30px;border-radius:50%;overflow:hidden;border:2px dashed color-mix(in srgb,var(--text) 40%,transparent);display:grid;place-items:center;cursor:pointer;font-size:18px}
.rxa-col input{opacity:0;position:absolute;pointer-events:none}
.rxa-fon{display:grid;grid-template-columns:repeat(auto-fill,minmax(130px,1fr));gap:12px;margin-top:10px}
.rxa-fon button{min-height:74px;position:relative;aspect-ratio:16/10;border-radius:calc(14px * var(--rx-radio));border:2px solid transparent;cursor:pointer;color:#fff;font:inherit;font-weight:600;display:flex;align-items:flex-end;padding:10px;background:radial-gradient(circle at 70% 30%,var(--a),var(--b) 75%);overflow:hidden;transition:transform .35s cubic-bezier(.34,1.56,.64,1),border-color .2s,box-shadow .3s;text-shadow:0 1px 6px rgba(0,0,0,.6)}
.rxa-fon button::before{content:"";position:absolute;inset:-50%;background:conic-gradient(from 0deg,transparent,rgba(255,255,255,.18),transparent 30%);animation:rxaGira calc(6s * var(--rx-vel)) linear infinite;opacity:.6}
.rxa-fon button span{position:relative}
.rxa-fon button:hover{transform:translateY(-3px) scale(1.03)}
.rxa-fon button[aria-pressed=true]{border-color:#fff;box-shadow:0 0 0 3px var(--rx-acento),0 12px 30px color-mix(in srgb,var(--rx-acento) 40%,transparent)}
@keyframes rxaGira{to{transform:rotate(1turn)}}
.rxa-key{font:600 .9em "Cascadia Code",Consolas,monospace;color:inherit;padding:8px 14px;border-radius:10px;border:1px solid color-mix(in srgb,var(--text) 20%,transparent);border-bottom-width:3px;background:color-mix(in srgb,var(--text) 6%,transparent);cursor:pointer;min-width:90px}
.rxa-key.esc{border-color:var(--rx-acento);animation:rxaLat 1s ease-in-out infinite}
@keyframes rxaLat{50%{box-shadow:0 0 0 4px color-mix(in srgb,var(--rx-acento) 35%,transparent)}}
.rxa-bt{font:inherit;font-weight:600;color:inherit;padding:9px 16px;border-radius:calc(12px * var(--rx-radio));border:1px solid color-mix(in srgb,var(--text) 18%,transparent);background:color-mix(in srgb,var(--text) 7%,transparent);cursor:pointer}
.rxa-bt.peligro{border-color:#ff4d4d88;color:#ff8a8a}
.rxa-nota{margin:0;opacity:.7;font-size:.92em}
.rxa-demo{display:flex;gap:12px;flex-wrap:wrap;padding:6px 0}
.rxa-nada{text-align:center;opacity:.65;padding:60px 0}
.rxa-toast{position:fixed;left:50%;bottom:26px;translate:-50% 20px;opacity:0;z-index:99;padding:11px 18px;border-radius:12px;background:rgba(16,11,26,.95);border:1px solid color-mix(in srgb,var(--text) 14%,transparent);color:#f5f1ff;font:14px "Segoe UI",system-ui,sans-serif;transition:opacity .25s,translate .4s cubic-bezier(.34,1.56,.64,1)}
.rxa-toast.on{opacity:1;translate:-50% 0}
.rxa-fps{position:fixed;right:10px;bottom:10px;z-index:120;padding:4px 8px;border-radius:8px;background:rgba(0,0,0,.6);color:#9effb0;font:12px Consolas,monospace;pointer-events:none}
.rxa.ent{animation:rxaEnt calc(.45s * var(--rx-vel)) cubic-bezier(.16,1,.3,1)}
.rxa.sal{animation:rxaEnt calc(.25s * var(--rx-vel)) ease-in reverse forwards}
@keyframes rxaEnt{from{opacity:0}}
@media(max-width:760px){.rxa-fila{grid-template-columns:1fr}.rxa-col{justify-content:flex-start}}
:root{--rx-sombra:1;--rx-borde:1;--rx-blur-menu:0px}
.rxa-tarj{border-color:rgba(255,255,255,calc(.09 * var(--rx-borde)));box-shadow:0 calc(18px * var(--rx-sombra)) calc(50px * var(--rx-sombra)) rgba(0,0,0,calc(.35 * var(--rx-sombra)))}
[data-rx-scroll=finas] ::-webkit-scrollbar{width:8px;height:8px}[data-rx-scroll=finas] ::-webkit-scrollbar-thumb{background:color-mix(in srgb,var(--text) 18%,transparent);border-radius:8px}[data-rx-scroll=finas] ::-webkit-scrollbar-track{background:transparent}
[data-rx-scroll=ocultas] ::-webkit-scrollbar{width:0;height:0}
[data-rx-foco=si] :focus-visible{outline:3px solid #fff!important;outline-offset:3px!important;box-shadow:0 0 0 6px var(--rx-acento)!important}
[data-rx-enlaces=si] a{text-decoration:underline!important}
[data-rx-cursor=grande],[data-rx-cursor=grande] *{cursor:url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='32' height='32'%3E%3Cpath d='M2 2l11 27 4-11 11-4z' fill='white' stroke='black' stroke-width='2'/%3E%3C/svg%3E") 2 2,auto!important}
[data-rx-cursor=enorme],[data-rx-cursor=enorme] *{cursor:url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='48' height='48'%3E%3Cpath d='M3 3l16 40 6-16 16-6z' fill='white' stroke='black' stroke-width='3'/%3E%3C/svg%3E") 3 3,auto!important}
[data-rx-iconos=relleno] .rxa-mod svg{fill:currentColor;fill-opacity:.25}[data-rx-iconos=duotono] .rxa-mod svg{fill:var(--rx-acento);fill-opacity:.3}
[data-rx-contraste=si] .rxa-de,[data-rx-contraste=si] .rxa-nota{opacity:.9}[data-rx-contraste=si] .rxa-tarj{border-color:color-mix(in srgb,var(--text) 30%,transparent)}
[data-rx-densidad=compacta] .rxa-fila{padding:10px 18px}[data-rx-densidad=amplia] .rxa-fila{padding:22px 24px}
.rxa-pal{display:grid;grid-template-columns:repeat(auto-fill,minmax(118px,1fr));gap:10px;margin-top:10px}
.rxa-pal button{display:grid;gap:7px;padding:8px;font:inherit;font-size:.9em;color:inherit;cursor:pointer;border-radius:calc(14px * var(--rx-radio));border:2px solid var(--line);background:none;transition:transform .25s,border-color .2s}
.rxa-pal button i{height:44px;border-radius:calc(9px * var(--rx-radio));background:linear-gradient(135deg,var(--a) 0 36%,var(--b) 36% 64%,var(--p) 64%)}
.rxa-pal button:hover{transform:translateY(-3px)}.rxa-pal button[aria-pressed=true]{border-color:var(--text);font-weight:700}
.rxa-pal button[data-v=mano][aria-pressed=false]{display:none}
.rxa-prev{display:flex;flex-wrap:wrap;gap:14px;align-items:center;padding:14px;border-radius:var(--radius);background:var(--panel);border:1px solid var(--line)}
.rxa-prev h3{margin:0;font-family:var(--font-title)}.rxa-prev p{margin:0;color:var(--muted)}.rxa-prev .barra{width:140px}.rxa-prev .barra i{width:60%}
`;
function css() { if (!document.getElementById('rxa-css')) { const s = document.createElement('style'); s.id = 'rxa-css'; s.textContent = CSS; document.head.append(s); } }
const esc = t => String(t ?? '').replace(/[&<>"']/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));
const sinTilde = t => String(t).normalize('NFD').replace(/[̀-ͯ]/g, '').toLowerCase();
function toast(txt) { const t = document.createElement('div'); t.className = 'rxa-toast'; t.textContent = txt; document.body.append(t); requestAnimationFrame(() => t.classList.add('on')); setTimeout(() => { t.classList.remove('on'); setTimeout(() => t.remove(), 400); }, 2200); }

/* ---------- controles ---------- */
function control(a, val, L) {
  switch (a.t) {
    case 'paletas': return `<div class="rxa-pal" role="group" aria-label="${esc(a.e)}" data-k="${a.k}">${a.ops.map(([v, t, x, y, p]) => `<button data-v="${v}" style="--a:${x};--b:${y};--p:${p}" aria-pressed="${val === v}"><i></i>${esc(v === 'mano' ? U(L, 'aMano') : v === 'auto' ? U(L, 'automatico') : t)}</button>`).join('')}</div>`;
    case 'interruptor': return `<button class="rxa-sw" role="switch" aria-checked="${!!val}" aria-label="${esc(a.e)}" data-k="${a.k}"></button>`;
    case 'deslizador': return `<div class="rxa-sl"><input type="range" min="${a.min}" max="${a.max}" step="${a.paso}" value="${val ?? a.min}" aria-label="${esc(a.e)}" data-k="${a.k}"><output>${val}${a.u || ''}</output></div>`;
    case 'opciones': return `<div class="rxa-seg" role="group" aria-label="${esc(a.e)}" data-k="${a.k}"><i></i>${a.ops.map(([v, t]) => `<button data-v="${esc(v)}" aria-pressed="${String(v) === String(val)}">${a.muestra ? `<i class="rxa-mu" data-rx-muestra="${esc(v)}"></i>` : ''}${esc(t)}</button>`).join('')}</div>`;
    case 'lista': return `<select class="rxa-sel" aria-label="${esc(a.e)}" data-k="${a.k}">${a.ops.map(([v, t]) => `<option value="${esc(v)}"${String(v) === String(val) ? ' selected' : ''}>${esc(t)}</option>`).join('')}</select>`;
    case 'color': return `<div class="rxa-col" role="group" aria-label="${esc(a.e)}" data-k="${a.k}">${a.ops.map(c => c === 'auto' ? `<button class="auto" data-v="auto" aria-pressed="${val === 'auto'}" data-rx-tip="${U(L, 'automatico')}" aria-label="${U(L, 'automatico')}"></button>` : `<button style="--c:${c}" data-v="${c}" aria-pressed="${val === c}" aria-label="${c}"></button>`).join('')}<label data-rx-tip="${U(L, 'otroColor')}">+<input type="color" data-color="${a.k}" value="${/^#[0-9a-f]{6}$/i.test(val) ? val : '#ff7a3d'}"></label></div>`;
    case 'fondos': return `<div class="rxa-fon" data-k="${a.k}">${(a.ops || FONDOS_L).map(([id, n, g]) => { const [x, y] = g.split(','); return `<button data-v="${id}" style="--a:${x};--b:${y}" aria-pressed="${val === id}"><span>${n}</span></button>`; }).join('')}</div>`;
    case 'tecla': return `<button class="rxa-key" data-k="${a.k}" data-rx-tip="${U(L, 'pulsaCambiar')}">${esc(val)}</button>`;
    case 'boton': return `<button class="rxa-bt rxi-b${a.peligro ? ' peligro' : ''}" data-accion="${a.accion}">${esc(a.txt)}</button>`;
    case 'info': return a.html || '';
  }
  return '';
}
function moverPildora(seg, animar) {
  const b = seg.querySelector('[aria-pressed=true]'), i = seg.querySelector('i'); if (i) i.style.opacity = b ? 1 : 0; if (!b || !i) return;
  const nuevo = { left: b.offsetLeft + 'px', top: b.offsetTop + 'px', width: b.offsetWidth + 'px', height: b.offsetHeight + 'px' };
  if (animar && i.animate && i.style.left) i.animate([{ left: i.style.left, top: i.style.top, width: i.style.width, height: i.style.height }, nuevo], { duration: 420, easing: 'cubic-bezier(.34,1.56,.64,1)' });
  Object.assign(i.style, nuevo);
}

// Tiempos de arranque que guarda integracion.js («rex.arranque»: [{ v, ms, lento }], el más nuevo al final).
function textoArranque() {
  let l = []; try { l = JSON.parse(localStorage.getItem('rex.arranque') || '[]'); } catch (e) {}
  if (!l.length) return '—';
  const s = ms => (ms / 1000).toFixed(1).replace('.', ',') + ' s', u = l[l.length - 1];
  return `${s(u.ms)} · ⌀ ${s(l.reduce((t, x) => t + x.ms, 0) / l.length)} (${l.length})` + (u.lento ? ` · ${u.lento[0]}: ${s(u.lento[1])}` : '');
}

/* ---------- pantalla ---------- */
function montar(el, op) {
  css();
  const o = Object.assign({ perfilId: null, fondo: null, version: '', categoria: null, alCambiar: null, acciones: {} }, op || {});
  let v = Object.assign({}, DEF, o.valores || {}, { porFondo: (o.valores && o.valores.porFondo) || {} });
  if (root.RexIdioma && !(o.valores && o.valores['idioma.app'])) v['idioma.app'] = root.RexIdioma.actual || v['idioma.app'];
  v['ui.modo'] = modoDe(v);
  const idF = () => v['fondo.id'] || (o.fondo && o.fondo.info ? o.fondo.info().fondo : '');
  const L = v['idioma.app'] || 'es'; const a2 = a => tr(a, L);
  const raiz = document.createElement('div'); raiz.className = 'rxa' + (o.embebido ? ' emb' : ''); raiz.setAttribute('data-no-traducir', '');
  raiz.setAttribute('role', 'dialog'); raiz.setAttribute('aria-label', U(L, 'titulo')); raiz.lang = L;
  const lupa = '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><circle cx="11" cy="11" r="7"/><path d="m20 20-4-4"/></svg>';
  raiz.innerHTML = `<div class="rxa-cab" data-no-traducir><button class="rxa-bt rxa-volver" hidden>‹ ${U(L, 'todos')}</button><h2 hidden></h2><button class="rxa-bt rxa-rsec" data-rst="" hidden>${U(L, 'restablecerSeccion')}</button>
    <div class="rxa-bus">${lupa}<input type="search" placeholder="${U(L, 'buscar')}" aria-label="${U(L, 'buscar')}"></div>${o.embebido ? '' : `<button class="rxa-cerrar" aria-label="${U(L, 'cerrar')}" data-rx-tip="${U(L, 'cerrarEsc')}">✕</button>`}</div>
    <div class="rxa-mods" data-no-traducir>${GRUPOS.map(([g, n]) => `<h4>${U(L, 'g_' + g) || n}</h4><div class="rxa-rej">${MODULOS.filter(x => x.grupo === g).map(x => `<button class="rxa-mod" data-mod="${x.id}"><span><svg viewBox="0 0 24 24"><path d="${x.icono}"/></svg></span><b>${catNombre(L, x.id)}</b><small>${frase(L, x)}</small><em></em></button>`).join('')}</div>`).join('')}</div>
    <div class="rxa-cont">${MODULOS.map(x => { const t = `<div class="rxa-tarj" data-no-traducir>${A.filter(a => a.c === x.id && !a.oculto).map(fila).join('')}</div>`, e = '<div class="rxa-ext"></div>'; return `<section class="rxa-sec" data-sec="${x.id}" hidden><h3 data-no-traducir>${catNombre(L, x.id)}</h3>${x.arriba ? e + t : t + e}</section>`; }).join('')}<p class="rxa-nada" data-no-traducir hidden>${U(L, 'nada')}</p></div>`;
  function fila(a0) {
    const a = Object.assign({}, a0, a2(a0)), ancha = a.t === 'fondos' || a.t === 'paletas' || (a.t === 'info' && a.k !== 'ac.version');
    const busca = sinTilde([a.e, a.d, a0.e, a0.d, catNombre(L, a.c), catNombre('es', a.c)].filter(Boolean).join(' '));
    return `<div class="rxa-fila${ancha ? ' ancha' : ''}" data-fila="${a.k}" data-busca="${esc(busca)}">
      <div><div class="rxa-et">${esc(a.e)}${'def' in a && a.k !== 'fondo.id' && a.k !== 'ui.modo' && a.k !== 'col.paleta' ? `<button class="rxa-rst" data-rk="${a.k}" aria-label="${U(L, 'porDefecto')}" data-rx-tip="${U(L, 'porDefecto')}">↺</button>` : ''}</div>${a.d ? `<div class="rxa-de">${esc(a.d)}</div>` : ''}</div>
      ${control(a, valorVisible(a.k), L)}</div>`;
  }
  function valorVisible(k) { if (k === 'fondo.id') return idF(); const pf = v['fondo.soloEste'] && VISUALES.includes(k) && v.porFondo[idF()]; return pf && k in pf ? pf[k] : v[k]; }
  (o.embebido ? el : document.body).append(raiz);
  const ver = raiz.querySelector('[data-rxa-version]'); if (ver) ver.textContent = 'REX ' + (o.version || '') + ' · ' + U(L, 'version') + ' ' + api.version;
  const arr = raiz.querySelector('[data-rxa-arranque]'); if (arr) arr.textContent = textoArranque();
  if (!o.embebido && !o._sinEntrada) { raiz.classList.add('ent'); setTimeout(() => raiz.classList.remove('ent'), 700); }

  const muestras = () => root.RexMascota?.muestras(raiz, v['masc.personaje']); muestras();
  /* las tarjetas que ya existían se mueven aquí (conservan sus botones) y vuelven a su sitio al cerrar */
  const prestadas = [];
  MODULOS.forEach(x => (x.tarjetas || []).forEach(id => {
    const n = document.getElementById(id); if (!n) return;
    const marca = document.createComment(id); n.before(marca); prestadas.push([n, marca]);
    raiz.querySelector(`[data-sec="${x.id}"] .rxa-ext`).append(n);
  }));
  function devolver() { prestadas.splice(0).forEach(([n, marca]) => { n.hidden = false; marca.replaceWith(n); }); }
  MODULOS.forEach(x => {
    const s = raiz.querySelector(`[data-sec="${x.id}"]`), t = s.querySelector('.rxa-tarj'), ext = [...s.querySelector('.rxa-ext').children];
    t.hidden = !t.children.length;
    const n = t.children.length + ext.reduce((k, c) => k + Math.max(1, c.querySelectorAll('[data-fila]').length), 0);
    raiz.querySelector(`[data-mod="${x.id}"] em`).textContent = U(L, 'nAjustes').replace('{n}', n);
  });
  function marcar() {
    A.forEach(a => { if (!('def' in a) || a.k === 'fondo.id') return; const f = raiz.querySelector(`[data-fila="${a.k}"]`); if (f) f.classList.toggle('cambiado', String(valorVisible(a.k)) !== String(a.def)); });
  }
  function pintarValor(k) {
    const a = A.find(x => x.k === k); const val = valorVisible(k); const f = raiz.querySelector(`[data-fila="${k}"]`); if (!a || !f) return;
    if (a.t === 'interruptor') f.querySelector('.rxa-sw').setAttribute('aria-checked', !!val);
    if (a.t === 'deslizador') { const i = f.querySelector('input'); i.value = val; rellenar(i); }
    if (a.t === 'opciones' || a.t === 'color' || a.t === 'fondos' || a.t === 'paletas') { f.querySelectorAll('[data-v]').forEach(b => b.setAttribute('aria-pressed', String(b.dataset.v) === String(val))); const s = f.querySelector('.rxa-seg'); if (s) moverPildora(s, true); }
    if (a.t === 'lista') f.querySelector('select').value = val;
    if (a.t === 'tecla') f.querySelector('.rxa-key').textContent = val;
  }
  function rellenar(i) { const a = A.find(x => x.k === i.dataset.k); i.style.setProperty('--p', ((i.value - i.min) / (i.max - i.min) * 100) + '%'); i.nextElementSibling.textContent = i.value + (a.u || ''); }
  let tGuardar = 0;
  function ponerModo(m) {
    if (!MODOS[m]) return;
    const cambian = Object.keys(MODOS[m]).filter(k => String(v[k]) !== String(MODOS[m][k]));
    Object.assign(v, MODOS[m], { 'ui.modo': m }); cambian.forEach(pintarValor); pintarValor('ui.modo');
    aplicar(v, { fondo: o.fondo }); marcar(); guardar(o.perfilId, v);
    if (o.alCambiar) { cambian.forEach(k => o.alCambiar(k, v[k], v)); o.alCambiar('ui.modo', m, v); }
  }
  function poner(k, val) {
    const a = A.find(x => x.k === k);
    if (a && a.t === 'deslizador') val = +val;
    if (a && a.t === 'opciones' && typeof a.def === 'number') val = +val;
    if (k === 'ui.modo') return ponerModo(val);
    if (k[0] === '_') { /* solo refrescar */ }
    else if (v['fondo.soloEste'] && VISUALES.includes(k)) { const id = idF(); v.porFondo[id] = Object.assign({}, v.porFondo[id] || {}, { [k]: val }); }
    else v[k] = val;
    if (a && a.al) (a.al(val, v) || []).forEach(x => { pintarValor(x); if (o.alCambiar && x !== k) o.alCambiar(x, v[x], v); });
    if (k === 'fondo.id' || k === 'fondo.soloEste') VISUALES.forEach(pintarValor);
    if (v['ui.modo'] !== modoDe(v)) { v['ui.modo'] = modoDe(v); pintarValor('ui.modo'); }
    aplicar(v, { fondo: o.fondo }); marcar();
    if (o.alCambiar) o.alCambiar(k, val, v);
    if (k === 'idioma.app' || k === '_import' || k === '_todo') { guardar(o.perfilId, v); if ((v['idioma.app'] || 'es') !== L) return rehacer(); }
    if (k === 'masc.personaje') muestras();
    clearTimeout(tGuardar); // solo los deslizadores esperan: lo demás se guarda ya, por si se cierra REX enseguida
    if (a && a.t === 'deslizador') tGuardar = setTimeout(() => guardar(o.perfilId, v), 300); else guardar(o.perfilId, v);
  }

  raiz.querySelectorAll('.rxa-sl input').forEach(i => { rellenar(i); i.addEventListener('input', () => { rellenar(i); poner(i.dataset.k, i.value); }); });
  raiz.querySelectorAll('select[data-k]').forEach(s => s.addEventListener('change', () => poner(s.dataset.k, s.value)));
  raiz.addEventListener('click', e => {
    const sw = e.target.closest('.rxa-sw'); if (sw) { const n = sw.getAttribute('aria-checked') !== 'true'; sw.setAttribute('aria-checked', n); poner(sw.dataset.k, n); return; }
    const op = e.target.closest('[data-k] [data-v]'); if (op) { const g = op.closest('[data-k]'); g.querySelectorAll('[data-v]').forEach(b => b.setAttribute('aria-pressed', b === op)); if (g.classList.contains('rxa-seg')) moverPildora(g, true); poner(g.dataset.k, op.dataset.v); return; }
    const rk = e.target.closest('[data-rk]'); if (rk) { const a = A.find(x => x.k === rk.dataset.rk); if (v['fondo.soloEste'] && VISUALES.includes(a.k) && v.porFondo[idF()]) delete v.porFondo[idF()][a.k]; else v[a.k] = a.def; pintarValor(a.k); poner(a.k, valorVisible(a.k)); return; }
    const rs = e.target.closest('[data-rst]'); if (rs) { A.filter(a => a.c === rs.dataset.rst && 'def' in a).forEach(a => { v[a.k] = a.def; pintarValor(a.k); }); if (rs.dataset.rst === 'fondo') delete v.porFondo[idF()]; poner('_seccion', rs.dataset.rst); toast(U(L, 'seccionRestablecida')); return; }
    const c = e.target.closest('.rxa-mod'); if (c) { irA(c.dataset.mod); return; }
    if (e.target.closest('.rxa-volver')) { const id = actual; bus.value = ''; irA(null); raiz.querySelector(`[data-mod="${id}"]`)?.focus(); return; }
    const ac = e.target.closest('[data-accion]'); if (ac) { accion(ac.dataset.accion, ac); return; }
    const kb = e.target.closest('.rxa-key'); if (kb) { capturar(kb); return; }
    const cb = e.target.closest('[data-rxb-carga]'); if (cb && root.RexBotones) { root.RexBotones.cargando(cb, new Promise(r => setTimeout(r, 1400))); return; }
    if (e.target.closest('.rxa-cerrar')) cerrar();
  });
  raiz.querySelectorAll('input[data-color]').forEach(i => i.addEventListener('input', () => { i.closest('.rxa-col').querySelectorAll('[data-v]').forEach(b => b.setAttribute('aria-pressed', 'false')); poner(i.dataset.color, i.value); }));

  // teclas
  function capturar(b) {
    b.classList.add('esc'); b.textContent = U(L, 'pulsaCombinacion');
    const fn = e => {
      e.preventDefault(); e.stopPropagation(); if (['Control', 'Shift', 'Alt', 'Meta'].includes(e.key)) return;
      removeEventListener('keydown', fn, true); b.classList.remove('esc');
      if (e.key === 'Escape') { b.textContent = valorVisible(b.dataset.k); return; }
      const t = [e.ctrlKey && 'Ctrl', e.altKey && 'Alt', e.shiftKey && 'Shift', e.key.length === 1 ? e.key.toUpperCase() : e.key].filter(Boolean).join('+');
      const choque = A.find(a => a.t === 'tecla' && a.k !== b.dataset.k && v[a.k] === t);
      if (choque) { toast(U(L, 'yaSeUsa').replace('{t}', t).replace('{e}', a2(choque).e)); b.textContent = valorVisible(b.dataset.k); return; }
      b.textContent = t; poner(b.dataset.k, t);
    };
    addEventListener('keydown', fn, true);
  }
  // acciones
  async function accion(n, btn) {
    if (o.acciones[n]) return o.acciones[n](v, btn);
    if (n === 'fpsPermiso') return root.RexEscritorio?.fpsPermiso(btn);
    if (n === 'tutorial') return root.RexRecorrido?.abrir();
    if (n === 'preguntas') return root.RexPreguntas?.abrir();
    if (n === 'abrirDatos') return (root.rexInvoke || root.__TAURI__?.core.invoke)?.('abrir_datos').catch(e => toast(String(e)));
    if (n === 'limpiarCache') { if (!o.embebido) cerrar(); return root.RexLimpieza?.abrir(); }
    if (n === 'problema') return window.RexAyuda?.abrir();
    if (n === 'opinar') return window.RexAyuda?.opinar();
    if (n === 'novedades' && root.RexActualizaciones) { if (!o.embebido) cerrar(); return root.RexActualizaciones.abrir(); }
    if (n === 'exportar') { const b = new Blob([JSON.stringify({ rex: 'ajustes', version: 2, valores: v, pref: root.RexAjustesClasico?.otros() }, null, 2)], { type: 'application/json' }); const a = document.createElement('a'); a.href = URL.createObjectURL(b); a.download = 'REX_ajustes.json'; a.click(); setTimeout(() => URL.revokeObjectURL(a.href), 2000); toast(U(L, 'exportados')); }
    if (n === 'importar') { const i = document.createElement('input'); i.type = 'file'; i.accept = '.json,application/json'; i.onchange = async () => { try { const d = JSON.parse(await i.files[0].text()); if (d.rex === 'ajustes') { v = Object.assign({}, DEF, { porFondo: {}, _mig: 1 }, d.valores); root.RexAjustesClasico?.ponerOtros(d.pref); } else if (d.rex === 'ajustes-clasico' && root.RexAjustesClasico) root.RexAjustesClasico.migrar(v, d.valores); else throw 0; A.forEach(a => pintarValor(a.k)); poner('_import', 1); toast(U(L, 'importados')); } catch (e) { toast(U(L, 'noEsArchivo')); } }; i.click(); }
    if (n === 'restablecer') { if (btn.dataset.seguro !== '1') { btn.dataset.seguro = '1'; const t0 = btn.textContent; btn.textContent = U(L, 'seguro'); setTimeout(() => { btn.dataset.seguro = ''; btn.textContent = t0; }, 3500); return; } v = Object.assign({}, DEF, { porFondo: {}, _mig: 1, 'tr.proveedor': v['tr.proveedor'], 'tr.lote': v['tr.lote'] }); root.RexAjustesClasico?.ponerOtros({ fondo: true, adaptable: true, fondoAnim: 'suave' }); A.forEach(a => pintarValor(a.k)); poner('_todo', 1); btn.dataset.seguro = ''; toast(U(L, 'todoRestablecido')); }
    if (n === 'fondoEscritorio') { if (!o.embebido) cerrar(); return root.RexFondoEscritorio?.abrir(); }
    if (n === 'fondoImagen' && !o.acciones.fondoImagen && o.fondo && o.fondo.imagen) { const i = document.createElement('input'); i.type = 'file'; i.accept = 'image/*'; i.onchange = async () => { await o.fondo.imagen(i.files[0]); v['fondo.id'] = 'imagen'; pintarValor('fondo.id'); poner('fondo.id', 'imagen'); }; i.click(); }
  }
  // rejilla <-> módulo <-> resultados de búsqueda
  let actual = null;
  const cont = raiz.querySelector('.rxa-cont'), bus = raiz.querySelector('.rxa-bus input');
  function pintarVista() {
    const q = sinTilde(bus.value.trim()); let hay = 0; raiz.classList.toggle('buscando', !!q);
    raiz.querySelector('.rxa-mods').hidden = !!q || !!actual;
    raiz.querySelectorAll('.rxa-sec').forEach(s => {
      let n = 0;
      s.querySelectorAll('.rxa-fila').forEach(f => { const ok = !q || f.dataset.busca.includes(q); f.classList.toggle('oculta', !ok); if (ok) n++; });
      [...s.querySelector('.rxa-ext').children].forEach(c => { const ok = !q || sinTilde(c.textContent + ' ' + catNombre(L, s.dataset.sec)).includes(q); c.hidden = !ok; if (ok) n++; });
      const t = s.querySelector('.rxa-tarj'); t.hidden = !t.querySelector('.rxa-fila:not(.oculta)');
      s.hidden = q ? !n : s.dataset.sec !== actual; if (q) hay += n;
    });
    raiz.querySelector('.rxa-nada').hidden = !q || !!hay;
    const solo = !q && !!actual, h = raiz.querySelector('.rxa-cab h2'), r = raiz.querySelector('.rxa-rsec');
    raiz.querySelector('.rxa-volver').hidden = !q && !actual; h.hidden = r.hidden = !solo;
    if (solo) { h.textContent = catNombre(L, actual); r.dataset.rst = actual; r.hidden = !A.some(a => a.c === actual && 'def' in a); }
    requestAnimationFrame(() => raiz.querySelectorAll('.rxa-seg').forEach(x => moverPildora(x)));
  }
  function irA(id) {
    actual = MODULOS.some(x => x.id === id) ? id : null; if (actual) bus.value = ''; pintarVista();
    const c = raiz.closest('.contenido') || (o.embebido ? null : raiz); if (c) c.scrollTop = 0;
  }
  // «‹ Todos los módulos» también limpia la búsqueda
  bus.addEventListener('input', pintarVista);
  bus.addEventListener('keydown', e => { if (e.key === 'Enter') { const f = raiz.querySelector('.rxa-sec:not([hidden]) .rxa-fila:not(.oculta)'); if (f) { f.scrollIntoView({ behavior: 'smooth', block: 'center' }); f.classList.remove('dest'); void f.offsetWidth; f.classList.add('dest'); } } });
  // teclado
  function tecla(e) {
    if (e.key === 'Escape' && !e.defaultPrevented && !raiz.querySelector('.rxa-key.esc') && !document.querySelector('.rxd-fondo,#paleta.abierta')) {
      if (actual || bus.value) { e.preventDefault(); bus.value = ''; irA(null); } else if (!o.embebido) cerrar();
    }
    if ((e.ctrlKey && e.key === 'f') || (e.key === '/' && document.activeElement.tagName !== 'INPUT')) { e.preventDefault(); bus.focus(); } }
  addEventListener('keydown', tecla);
  // Si el idioma cambia desde fuera (ventana de RexIdioma), guardar y repintar en el idioma nuevo.
  function otroIdioma(e) { const l = e.detail && e.detail.idioma; if (!l || l === (v['idioma.app'] || 'es') || !raiz.isConnected) return; v['idioma.app'] = l; guardar(o.perfilId, v); rehacer(); }
  addEventListener('rex:idioma', otroIdioma);
  function rehacer() {
    const donde = actual; removeEventListener('keydown', tecla); removeEventListener('rex:idioma', otroIdioma); devolver(); raiz.remove();
    const n = montar(el, Object.assign({}, o, { valores: v, categoria: donde, _sinEntrada: true })); Object.assign(api2, n);
  }
  function cerrar() { removeEventListener('keydown', tecla); removeEventListener('rex:idioma', otroIdioma); clearTimeout(tGuardar); guardar(o.perfilId, v); devolver(); if (o.embebido) raiz.remove(); else { raiz.classList.add('sal'); setTimeout(() => raiz.remove(), 260); } if (o.alCerrar) o.alCerrar(v); }

  irA(o.categoria);
  if (root.RexEfectos) { root.RexEfectos.tooltips && !root.__rxTips && (root.__rxTips = 1, root.RexEfectos.tooltips(document.body)); }
  if (root.RexBotones) root.RexBotones.activar(raiz);
  aplicar(v, { fondo: o.fondo }); marcar();
  const api2 = { el: raiz, cerrar, valores: () => JSON.parse(JSON.stringify(v)), ir: irA, mostrar(k, val) { v[k] = val; pintarValor(k); }, poner(k, val) { if (k === 'ui.modo') return ponerModo(val); if (k in v || k in DEF) { v[k] = val; pintarValor(k); poner(k, val); } } };
  return api2;
}
async function abrir(op) { const o = Object.assign({}, op || {}); if (!o.valores) o.valores = await cargar(o.perfilId); return montar(null, o); }

// Cambiar ajustes con el panel cerrado (menú junto al reloj, menú de la mascota): devuelve las claves que cambiaron.
const modo = (m, perfilId, ctx) => MODOS[m] ? cambiar(Object.assign({}, MODOS[m], { 'ui.modo': m }), perfilId, ctx) : [];
const cambiar = (nuevos, perfilId, ctx) => enFila(async () => {
  const v = await leer(perfilId), cambian = Object.keys(nuevos).filter(k => String(v[k]) !== String(nuevos[k]));
  Object.assign(v, ctx && ctx.fijos, nuevos); aplicar(v, ctx); await escribir(perfilId, v);
  return cambian;
});
const idiomaHoy = () => (api.v && api.v['idioma.app']) || 'es';
const nombresModo = () => tr(A.find(a => a.k === 'ui.modo'), idiomaHoy()).ops;
function sumarModulo(m) { const x = MODULOS.find(y => y.id === m.id); if (x) Object.assign(x, m, { tarjetas: [...new Set([...(x.tarjetas || []), ...(m.tarjetas || [])])] }); else MODULOS.push(Object.assign({ grupo: 'rex', nombre: m.id, frase: '', icono: '' }, m)); if (!x) categorias.push({ id: m.id, nombre: m.nombre }); }
function sumarAjuste(a, antesDe) { const i = A.findIndex(x => x.k === antesDe); A.splice(i < 0 ? A.length : i, 0, a); if ('def' in a) DEF[a.k] = a.def; }
const categorias = MODULOS.map(m => ({ id: m.id, nombre: m.nombre }));
const moduloDe = idTarjeta => MODULOS.find(m => (m.tarjetas || []).includes(idTarjeta))?.id;
const api = { sumarModulo, sumarAjuste, moduloDe, modo, cambiar, modoDe, nombresModo, texto: k => U(idiomaHoy(), k), abrir, montar, cargar, guardar, aplicar, DEF, catalogo: A, categorias, version: '2.0.0' };
root.RexAjustes = api;
if (typeof module === 'object' && module.exports) module.exports = api;
})(typeof window !== 'undefined' ? window : this);
