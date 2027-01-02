// REX · Copyright (C) 2026 CAZU · Licencia GPL-3.0-or-later (ver LICENSE).
// «Cómo ha crecido REX»: red neuronal con todo lo que ha mejorado REX, versión por versión.
// Se muestra arriba en la ventana de Actualizaciones (rex-actualizaciones.js), sin tocar ese archivo:
// un MutationObserver ve cuando se abre la ventana (.rxa-capa) y mete la red antes de la lista.
// Solo dibuja mientras la ventana está abierta. Funciona sin internet (la historia viene aquí dentro).
// API: RexCrecimiento.montar(elemento), RexCrecimiento.datos, RexCrecimiento.version
(function (root) {
  "use strict";
  const tr = s => (root.RexIdioma?.t ? RexIdioma.t(s) : s);
  const esc = s => String(s ?? "").replace(/[&<>"']/g, c => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" }[c]));

  const CAT = {
    tra: ["Traducción", "#8b7bff"], tru: ["Trucos y partidas", "#ff7ab6"], int: ["Interfaz", "#5ec8ff"], tel: ["Teléfono", "#45e0a8"],
    jue: ["Juegos y PC", "#ffc15e"], ren: ["Rendimiento", "#ff9a5e"], seg: ["Seguridad", "#b4f05e"],
  };
  // Historia pública (sin nombres de juegos ni detalles de fallos). futuro = aún no publicada.
  const DATOS = [
    { v: "0.31.0", f: "15 dic 2026", t: "REX renace", m: [["int", "App nueva desde cero, más rápida y ligera"], ["int", "Fondos animados, perfiles e intro con voz"], ["tra", "Traductor de juegos con IA"], ["tru", "Editores de partidas y trucos"], ["seg", "Código abierto (GPL-3.0)"]] },
    { v: "0.32.0", f: "15 dic 2026", t: "Más trucos", m: [["tru", "Puntos de habilidad y trucos por juego"], ["tru", "Congelador de memoria seguro"], ["ren", "Carga más suave"], ["int", "Actualizador incluido"]] },
    { v: "0.33.0", f: "16 dic 2026", t: "Llega el teléfono", m: [["tel", "App de Android: tu celular como control"], ["tel", "Conexión PC ↔ celular con PIN o QR"], ["int", "Pestaña Actualizaciones"], ["tru", "Más trucos"]] },
    { v: "0.33.1", f: "16 dic 2026", t: "Celular más pulido", m: [["tel", "Nuevo diseño en el celular"], ["tel", "Busca el PC solo en tu Wi-Fi"], ["tel", "Mando táctil configurable"], ["tel", "Juega RPG Maker en el celular"], ["seg", "Conexión con el celular más segura"]] },
    { v: "0.34.0", f: "16 dic 2026", t: "Nuevos traductores", m: [["tra", "Traductor para juegos AliceSoft"], ["tru", "Asistente fácil de trucos"], ["int", "Actualizar con un clic"], ["jue", "Versión para Linux"]] },
    { v: "0.34.1", f: "17 dic 2026", t: "Arreglos", m: [["int", "Las preguntas «¿Seguro?» esperan tu respuesta"], ["tel", "Aprobar el streaming ya funciona"]] },
    { v: "0.36.0", f: "18 dic 2026", t: "Traducción más lista", m: [["tra", "Diálogos de RPG Maker unidos"], ["tra", "Revisor que repite traducciones malas"], ["jue", "Reconoce ~130 motores de juego más"], ["ren", "Modo Extremo y energía en portátiles"], ["int", "Pantallas sin tirones"], ["tel", "Emparejar el streaming escribiendo el PIN en el PC"], ["tra", "Glosario automático por juego"], ["tra", "Entiende quién habla y el contexto"], ["tra", "Si un traductor falla, usa otro"], ["tra", "Traductor local con Ollama"], ["jue", "RPG Maker XP, VX, VX Ace, 2000 y 2003"], ["tru", "Recuerda tus trucos por juego"], ["int", "Progreso en la barra de tareas"], ["int", "Botón «Algo no funciona»"], ["int", "Red neuronal en Traducir"], ["tra", "Ren'Py, ChatGPT, DeepSeek, Google y LibreTranslate"], ["tru", "Trucos por motor (Godot, GameMaker, Unity…)"], ["ren", "Liberar RAM y cerrar apps al jugar"], ["tel", "Tutorial para conectar PC y celular"], ["tel", "Versión para iPhone"], ["int", "Fondos de foto animados"]] },
    { v: "0.37.0", f: "18 dic 2026", t: "Novelas, consolas y mandos", m: [["tra", "Traduce TyranoScript y Kirikiri"], ["tra", "Ren'Py: también menús y botones"], ["tra", "Traduce Unity y Wolf RPG"], ["jue", "Emuladores de consolas en el PC"], ["jue", "Mandos USB y Bluetooth en el celular y en el PC"], ["ren", "Menos RAM mientras juegas"], ["ren", "Biblioteca 12 veces más liviana"], ["tel", "Ajustes de pantalla del juego en el celular"], ["tel", "Conexión con el PC más estable"], ["tel", "Partidas de 2000/2003 separadas por juego"], ["int", "Botones que ya no congelan la ventana"], ["tra", "Guardado seguro de los archivos del juego"], ["tra", "La traducción ya no se queda pegada"], ["tra", "Más opciones de Tyrano traducidas"], ["int", "Versión de prueba para Mac"]] },
    { v: "0.38.0", f: "19 dic 2026", t: "Más cómodo, más juegos", m: [["seg", "Unity: REX pregunta antes de poner mods y avisa de antitrampas"], ["seg", "Descargas con huella comprobada"], ["seg", "Traductor en vivo cerrado a páginas web"], ["tra", "Traducción de prueba con el comienzo del juego"], ["tra", "Etiqueta honesta de qué motores traduce"], ["jue", "Reconoce Godot 4 con todo dentro del .exe"], ["jue", "La Biblioteca ya encuentra juegos como Crash Bandicoot"], ["int", "Mensajes claros cuando Windows no deja escribir"], ["jue", "Sigue al juego real aunque se abra con un lanzador"], ["int", "Un solo REX abierto a la vez"], ["int", "Actualiza al terminar de jugar o traducir"], ["tru", "Búsqueda de trucos con decimales redondeados"], ["int", "Informe «Algo no funciona» que siempre llega"], ["ren", "Modo Extremo: tú eliges qué se cierra"], ["int", "Descargas con progreso"], ["jue", "RPCS3: instala juegos .pkg"], ["int", "Accesible con lector de pantalla"], ["jue", "Importa tus juegos de Steam, GOG y Epic"], ["int", "Limpieza: mira cuánto ocupa REX y libera espacio"], ["jue", "PS4 (shadPS4) y PS5 (Kyty) experimentales, con aviso"], ["jue", "Reconoce el juego: nombre, portada y si ya viene en español"], ["tra", "Reaplica la traducción cuando el juego se actualiza"], ["tra", "El texto traducido cabe en el cuadro de diálogo"], ["tra", "Wolf RPG: objetos, menús y textos en pantalla"], ["tra", "Desempaca Data.wolf con permiso"], ["tra", "Kirikiri cifrado con KirikiriTools"], ["tel", "El celular usa el mismo traductor que el PC"], ["int", "Registro de errores que se adjunta a «Algo no funciona»"], ["tel", "El puente del celular se levanta solo si se cae"], ["int", "Ventanas de confirmar con el estilo de REX"], ["int", "Solo pide cerrar el juego si de verdad está abierto"], ["int", "Tiempo restante en las descargas"], ["tru", "Trucos sin saber el número: subió o bajó"], ["tru", "Trucos de 1 y 2 bytes para juegos viejos"], ["int", "Abrir REX al encender el PC"], ["int", "REX junto al reloj al cerrar"], ["int", "Atajos de teclado a tu gusto"], ["ren", "Mini monitor encima del juego"], ["int", "Arreglos chicos de diseño: botón repetido, títulos en Suave, avisos sobre la mascota"]] },
    { v: "0.38.1", f: "19 dic 2026", t: "Intro más limpia", m: [["int", "La mascota ya no sale en la carga ni en la intro"], ["int", "La intro empieza sin quedarse en pantalla vacía"], ["int", "La carga nunca se queda colgada"], ["int", "«Cómo ha crecido REX» ya no sale aplastado"], ["tel", "Moonlight se abre en Google Play sin dejar la app en blanco"], ["tel", "«Qué necesito» aparece al instante"], ["tel", "Buscar versión nueva avisa y tiene plan B"]] },
    { v: "0.38.2", f: "19 dic 2026", t: "Más juegos en el celular", m: [["tel", "Juegos Ren'Py dentro del celular"], ["tel", "RPG Maker MV/MZ con plugins de PC ya arranca en el celular"], ["tel", "Conexión PC-celular: IP correcta y búsqueda sin datos móviles"], ["tel", "PIN de Moonlight escrito en el PC"], ["tel", "Escanear el QR con la cámara sin cerrar la app"], ["tel", "Abrir Moonlight directo"], ["seg", "Ayuda con Firewall y red Pública de Windows"], ["tru", "Guardados de juegos Unity con copia .bak"], ["tru", "Cheats Unity en vivo con un botón"]] },
    { v: "0.38.3", f: "19 dic 2026", t: "Mando en Moonlight y monitor de FPS", m: [["tel", "Mando táctil de REX encima de Moonlight"], ["tel", "Burbuja ⚡ para esconder el mando, cambiar tamaño o abrir trucos"], ["tel", "Con un mando real el táctil se esconde solo"], ["jue", "El PC recibe el mando del celular como mando Xbox o teclado"], ["ren", "Los juegos abiertos desde Moonlight activan el modo rendimiento"], ["ren", "REX abre y cierra más rápido"], ["ren", "Modo Extremo más rápido y sin parar SysMain"], ["ren", "Fondos gastan mucho menos GPU y se paran con cualquier juego a pantalla completa"], ["int", "Interruptor «Fondo quieto»"], ["jue", "Mini monitor tipo Steam: FPS, frame generation y temperaturas"], ["jue", "Panel nativo en Rust: elige lado, tamaño, opacidad y datos"], ["tel", "El botón Salir del juego en el celular ya sale"], ["tel", "Cambiar nombre y portada de los juegos en el celular"]] },
    { v: "0.39.0", f: "22 dic 2026", t: "REX más bonito, más fuerte y con el celular", m: [["int", "Menú nuevo de 7 secciones, al lado"], ["int", "Cada juego tiene su página con pestañas"], ["int", "Actividad: cambios y versiones juntos"], ["int", "Ajustes por secciones, básicos o completos"], ["int", "Modos Bonito, Equilibrado y Liviano"], ["int", "Un solo ritmo de animaciones"], ["int", "16 mascotas en alta definición"], ["int", "10 mascotas nuevas de memes"], ["int", "Mascotas que bailan, saludan, celebran y trabajan"], ["int", "Mascota que da consejos de tus juegos, sube de amistad y gana gorros"], ["int", "«Para ti», resumen de la semana y estado de cada juego"], ["int", "Menú junto al reloj con tus juegos y arranque escondido"], ["int", "REX con mando"], ["int", "Errores que dicen qué hacer, con Reintentar"], ["jue", "«Preparar este juego»: copia de la partida, trucos, rendimiento y traducción de una vez"], ["jue", "Tu avance en cada juego: logros, misiones o cofres, nivel y última partida"], ["jue", "Juegos de Android en el PC con emulador o por cable"], ["ren", "Puntaje de tu PC y FPS aproximados por juego"], ["ren", "Potencia máxima: núcleos rápidos y overclock suave NVIDIA"], ["ren", "Potencia máxima en Radeon: límite de FPS, Anti-Lag, undervolt y overclock +5 % (solo dedicadas)"], ["ren", "Radeon integradas: Boost, Fluid Motion Frames y Super Resolution mientras juegas"], ["ren", "Extremo sigue a juegos que se vuelven a abrir"], ["ren", "Magpie se activa solo sobre el juego"], ["ren", "REX dice qué programas de reescalado tienes y consigue los que faltan"], ["ren", "Arranque sin quedarse pegado y efectos que se bajan solos"], ["ren", "App del celular más fluida: quita efectos sola si va lenta"], ["tra", "Traducir: en tu PC, en la nube o sin IA"], ["tra", "Ren'Py traduce más textos: menús, avisos, nombres y pantallas"], ["tra", "RPG Maker: nombres, moneda y textos de plugins"], ["tra", "Más motores reconocidos y aviso si aún no se traducen"], ["tru", "Trucos en vivo para casi todos los motores"], ["tru", "Menú dentro del juego para TyranoScript"], ["tru", "Editar partidas de Godot, GameMaker, Unreal, Tyrano y más"], ["tel", "Pasa juegos y partidas entre el PC y el celular, en los dos sentidos"], ["tel", "En el celular: abre .7z, mira y cambia la carpeta del juego, y trucos en partidas sin PC"], ["tel", "«Jugar aquí»: el celular te guía para ver los juegos del PC"], ["tel", "«Comprobar y arreglar» la conexión con el PC"], ["tel", "Pasa el juego o solo la partida, y avisa si las versiones son distintas"], ["tel", "Mando táctil: 4 direcciones, cruceta flotante y turbo"], ["tel", "Juegos Unity de PC en el celular con GameNative (experimental)"], ["tel", "Elegir y abrir tus juegos Android (.apk) desde REX"], ["tel", "Juegos RPG Maker que siguen aunque falten archivos"], ["tel", "Informe de por qué un juego no carga (Copiar informe)"], ["tel", "La lista de juegos ya no se aplasta: «Agregar juego» siempre a la vista"], ["tel", "XP/VX/VX Ace en el celular ya no pierden las partidas"], ["tel", "Buscar actualizaciones ya no se queda en «time out»"], ["seg", "Celular y puente más protegidos: archivos, portadas y red solo de tu casa"], ["seg", "El escáner avisa de más trucos raros y se confunde menos"], ["seg", "Aviso de antitrampas en los trucos"], ["seg", "La voz se comprueba con su huella antes de usarse"]] },
    { v: "0.40.0", f: "23 dic 2026", t: "Casita, mods y más juegos en el celular", m: [["int", "Casita: cada mascota tiene su casa, sus cosas y se decora arrastrando"], ["int", "Cajas con ruleta que se ganan usando REX, con 8 mascotas nuevas"], ["int", "Misiones diarias, racha con comodín, jefe de la semana, huevo y reto del mes"], ["int", "36 logros con medallas y premios, títulos y álbum de cromos"], ["int", "Pinta tu mascota y 12 gorros nuevos"], ["int", "Mascota y casita en 2D o pixel art, a tu elección"], ["int", "Preguntas de la primera vez y tutorial de un minuto"], ["int", "Sala: ruleta de juegos, plan de pendientes, torneo de portadas, lista de mejores y diario"], ["int", "Juegos rápidos: adivina la portada y atrapa palabras con tu mascota"], ["int", "Maratón con turnos y descansos, y duelo de la semana entre perfiles"], ["int", "Taller de portadas con filtros, marcos y pegatinas"], ["int", "Límite de tiempo, espacio por juego y probador de mando"], ["jue", "Gestor de mods en cada juego: agregar, ordenar, apagar y volver al original"], ["jue", "Reconoce el Launcher de Rockstar y sus juegos (GTA V Enhanced aparte)"], ["jue", "Herramientas por juego: ¿por qué no abre?, partidas con nombre, cronómetro por tramos, modo japonés y mover de disco"], ["jue", "Teclas y ratón automáticos en juegos de Android, con editor por juego"], ["jue", "REX avisa antes de abrir si un juego de Android puede fallar"], ["jue", "Arreglos: datos de Steam vacíos, emuladores con el mismo puerto y estadísticas por perfil"], ["jue", "Cada versión se prueba sola con juegos de muestra en Windows"], ["tru", "Unity: REX encuentra solo el dinero, la vida y el nivel"], ["tru", "Partidas: pestaña «Lo más común»"], ["tru", "Botones Mucho, Fijar y Volver atrás en vivo"], ["tru", "Partidas de RPG Maker 2000, 2003, XP, VX y Ace también en el PC"], ["tra", "¿Cuál suena mejor?: compara dos traducciones a ciegas y se queda la que elijas"], ["tra", "«Ya está traducido» solo sale cuando de verdad terminó y se aplicó"], ["ren", "Medidor antes y después con FPS, tirones y temperatura"], ["tel", "Celular: novelas Kirikiri y juegos de AliceSoft"], ["tel", "Celular: traducir RPG Maker XP/VX/Ace/2000/2003, Kirikiri y AliceSoft"], ["tel", "Prueba de Wi-Fi que dice qué calidad poner"]] },
    { v: "0.41.0", f: "23 dic 2026", t: "Traductor nuevo: rápido, fácil y para compartir", m: [["tra", "Traducir sin IA hasta 10 veces más rápido en Windows"], ["tra", "Con IA en la nube: varios pedidos a la vez, y baja solo si el servicio pide calma"], ["tra", "Traducir en 4 pasos, con un solo botón que dice qué sigue"], ["tra", "REX nota si el juego está en japonés, coreano, ruso o chino"], ["tra", "Parches de traducción para compartir: con tu nombre, y sin que el otro tenga REX"], ["tra", "Pon o quita los parches de otras personas"], ["tra", "Reconoce más textos: plugins de RPG Maker y más partes de Ren'Py"], ["tra", "Rescata las respuestas cortadas de la IA en vez de repetirlas enteras"], ["int", "Pregunta antes de cerrar y dice qué está en marcha"], ["int", "Avisa al entrar cuando hay una versión nueva, y la deja a la vista en Inicio y en el menú"], ["tel", "El celular también pregunta al abrir si quieres actualizar"], ["int", "Tutoriales más grandes y claros en el PC y el celular"], ["int", "Las ruletas giran y las actividades se animan siempre"], ["jue", "La ficha de cada juego dice su versión"], ["jue", "Actualizar un emulador ya no borra sus partidas"], ["tel", "Mando de REX encima de Moonlight: vuelve a tocar la pantalla cuando quieras y elige tus botones"], ["tel", "La pantalla se gira sola al jugar y eliges el lado"]] },
    { v: "0.42.0", f: "23 dic 2026", t: "Fondos nítidos y en tu escritorio", m: [["int", "Fondos nítidos: se dibujan a la resolución real de tu pantalla"], ["int", "Fotos más grandes: Cangrejo y un Júpiter nuevo"], ["int", "F9 esconde la interfaz y deja ver solo el fondo"], ["int", "Pon el fondo de REX en el escritorio de Windows: eliges cómo y por cuánto tiempo, y sigue con REX cerrado"], ["tel", "La bienvenida e Inicio cuentan que tus partidas pasan del PC al celular y al revés"], ["int", "Sala: «Jugar mientras tanto» abre el juego, Atrapa palabras cabe en pantallas pequeñas y nada queda ilegible sobre el fondo"], ["int", "Diseño Suave más legible y el globo de la mascota ya no se pone sobre los botones"], ["jue", "Arreglos en Herramientas y Mods: mover de disco y probador de mando"], ["tru", "Partidas: el nivel que pones en RPG Maker se queda, REX avisa antes de perder cambios y deshacer es más seguro"], ["tru", "Menú de trucos en vivo: nada se corta y nota cuando el juego se cierra"], ["jue", "Consolas: la Nintendo DS se toca con el ratón y las partidas se guardan solas"], ["ren", "«Deshacer optimización» devuelve todo como estaba"], ["ren", "Al cerrar un juego, el PC vuelve de verdad a tu plan de energía"], ["tel", "Más tiempo para aceptar en el PC un juego que llega del celular"], ["tel", "Pantalla Celular más clara: los pasos de Moonlight en orden y no se borra lo que escribes"], ["tel", "Al salir de un juego en el celular vuelves a Teléfono"]] },
    { v: "0.43.0", f: "23 dic 2026", t: "Trucos más fáciles y partidas a salvo", m: [["tru", "Trucos por nombre en varios idiomas en los juegos Unity, y cambiar la partida sin cerrar el juego"], ["tru", "Menú de trucos a tu gusto: tecla, tamaño, posición, opacidad, pausa y favoritos"], ["tru", "Dinero de GTA V en modo historia (Legacy y Enhanced), sin probar todavía"], ["tru", "Arreglo: la lista del menú salía en blanco en algunos juegos Ren'Py"], ["jue", "Cofre de partidas: si borras un juego sin querer, REX te devuelve tu progreso al reinstalarlo"], ["int", "Instalador nuevo en 5 idiomas; al desinstalar pregunta primero y conserva tus partidas"], ["int", "Más textos en inglés: mods, traductor, parches y preparar"], ["tel", "Ajustes en el celular: idioma, letra, vibración, batería y botones"], ["tel", "Mascota en el celular"], ["tel", "Igual que en el PC: copia idioma, color, fondo y mascota"], ["tel", "Los avisos te mandan a «Celular», que es donde está ahora la conexión"]] },
    { v: "0.44.0", f: "24 dic 2026", t: "Más motores, más trucos y la pantalla traducida", m: [["tra", "Traducir lo que sale en pantalla en casi cualquier juego (Alt+T, Alt+Y y Alt+Z)"], ["tra", "Corregir la traducción dentro del juego con F8 (RPG Maker MV/MZ, Ren'Py y Tyrano)"], ["tra", "Traduce juegos de Godot 3 y 4, sin tocar sus archivos"], ["tra", "Abre juegos guardados en un solo paquete: RPG Maker cifrado, NW.js y Enigma"], ["tra", "RPG Maker: más textos, con nombres, menús y guiones, y sin dañar lo que el juego compara"], ["tra", "Wolf RPG 3.5"], ["tru", "Al pulsar Insert eliges el menú: «En vivo» o «Partida guardada», con cómo funciona cada uno"], ["tru", "Menú de Insert mejorado en RPG Maker MV/MZ, Ren'Py y Tyrano: qué acaba de cambiar, fijar, deshacer, guardar y editar al grupo"], ["tru", "Partidas de RPG Maker XP, VX, Ace, 2000 y 2003, Ren'Py, Unreal, Godot y .NET: se ven y se cambian"], ["tru", "Buscar en vivo barras sin número, dar un paso atrás y comprobar que el cambio se quedó"], ["int", "Buscar escribiendo lo que quieres, en 9 idiomas (Ctrl+K)"], ["int", "Ajustes por módulos, todos a la vista"], ["int", "Módulo Colores: paletas, paneles y letra para toda la app"], ["int", "Comienzo en 3 pasos y un botón principal por juego"], ["tel", "Mando del celular: cruceta nueva de 8 direcciones, y RB ya no mueve al personaje"], ["tel", "Cerrar el mando, elegir qué botones salen y moverlos"], ["tru", "Arreglo: algunas partidas de RPG Maker MV cambiadas con REX no cargaban en el juego"], ["int", "Arreglo: algunos cambios en Ajustes no quedaban guardados"], ["int", "Decoración de Navidad: lucecitas, nieve y gorritos (se quita en Ajustes)"]] },
    { v: "0.45.0", f: "25 dic 2026", t: "PlayStation en el celular y fiestas de tu país", m: [["tel", "PS1, PSP y PS2 se juegan dentro de REX en el celular; PS3 con ARMSX3"], ["tel", "REX se ajusta solo a cada celular y sigues donde quedaste"], ["tru", "Trucos en vivo en PS1, PSP y PS2 con el rayo ⚡"], ["tru", "PES en PSP y PS2: busca un jugador por el apellido y cambia sus habilidades"], ["tru", "Recuperar partidas de PlayStation que el juego borró"], ["tru", "Trucos ya hechos y contador de FPS y temperatura dentro del juego"], ["tel", "Abre juegos en .iso, .zip, .7z o .rar (también en varias partes) sin que los descomprimas"], ["tel", "Archivos .rar, .zip y .7z con clave: REX te la pide y los abre"], ["tel", "Que se vea más detallado: resolución, texturas HD y nitidez según aguante tu celular"], ["tel", "Imágenes intermedias en PSP y PS2 para verse a más de 60 FPS (experimental)"], ["tru", "PES en PSP: cambia el marcador; y mejora a varios jugadores de una vez"], ["jue", "PSP en el PC con PPSSPP"], ["int", "Fiestas del mundo y de tu país: REX se decora solo"], ["int", "Regalo en cada fiesta: gorro, adorno para la casita y caja"], ["int", "Fiestas de Colombia, EE. UU., Venezuela, Perú y Argentina"], ["tel", "Juegos Unity de PC en el celular: se abren directo en GameNative, con modos ligero y estable, y Unity Web dentro de REX"], ["tel", "Juegos Ren'Py estables en el celular: usan menos memoria, abren más rápido y se guardan solos al salir"], ["tel", "Puntaje de tu celular según sus componentes y qué consolas aguanta"], ["tel", "El puntaje de tu celular aprende de la velocidad real de tus juegos"], ["tel", "La app abre siempre en la pestaña del celular"], ["tel", "El aviso de que el PC no está conectado sale una sola vez al día"], ["tel", "Biblioteca nueva: portadas grandes para tus juegos y cajas por consola en PlayStation"], ["tel", "Portada y fondo automáticos sacados del propio juego, y ＋ Agregar siempre a la vista"], ["tel", "Borra juegos desde el celular viendo cuánto espacio liberas, y tus partidas de RPG vuelven si lo agregas otra vez"], ["jue", "Logros en el celular: 20 medallas por jugar, guardar y traducir"], ["tel", "Pantalla completa de verdad al jugar en el celular"], ["tel", "Porcentaje, tiempo y archivo al descomprimir o abrir un juego"], ["tel", "El botón atrás vuelve un paso y no te saca de REX"], ["tel", "Desconecta el celular del PC con un botón"], ["tel", "Ficha de cada juego: carátula, datos y sinopsis (del juego, Steam, Wikipedia o VNDB, o escrita por ti)"], ["tel", "Si un juego de PS2 se cierra solo, REX dice la causa y ofrece modo seguro"], ["tel", "El contador de FPS se arrastra a donde quieras"]] },
    { v: "0.46.0", f: "26 dic 2026", t: "Emuladores en el PC y PSREX en el celular", m: [["jue", "Sección Emuladores del PC con tus juegos, carátulas, ficha y sinopsis"], ["jue", "PS1 y PSP se juegan dentro de REX en el PC, y PSP también con PSREX"], ["jue", "Lo que juegas en emuladores cuenta para minutos, racha y logros nuevos"], ["tru", "Panel dentro del juego en el PC: trucos, momentos guardados y ajustes"], ["tru", "Cambia partidas guardadas de PS1, PSP y PS2 en el PC"], ["jue", "Juegos en .zip, .7z y .rar con clave también en el PC"], ["tel", "PSREX, el PSP de REX, con Vulkan, amigos por wifi y partidas al PC"], ["tel", "PSREX busca solo los mejores ajustes; modo fresco, retroceder y pantalla ancha"], ["ren", "REX prueba cómo repartir la energía entre procesador y gráfica y se queda con lo que da más FPS"], ["ren", "Al cerrar un juego REX dice qué lo frenó: gráfica, procesador o RAM"], ["ren", "REX suelta RAM y no gasta gráfica mientras un juego lo tapa"], ["ren", "REX avisa si el juego usa la gráfica equivocada o llena su memoria"], ["int", "Mi PC reconoce si tienes APU o gráfica dedicada"], ["jue", "Juegos Unity a 1600×900 o 1280×720 para más FPS"], ["tel", "Modo liviano: REX deja su memoria al juego mientras juegas y vuelve solo al salir"], ["ren", "Si un juego de consola va lento en el celular, REX prueba los núcleos rápidos"], ["tel", "Banner grande y nítido con la foto completa al tocarlo"], ["tel", "Sinopsis en español, traducida si solo existe en otro idioma"]] },
    { v: "0.46.1", f: "26 dic 2026", t: "PSP y RPG Maker más fluidos en el celular", m: [["ren", "RPG Maker MV y MZ en el celular: sin tirones en mapas grandes"], ["ren", "PSP en el celular ya no pierde la mitad de las imágenes cuando el celular avisa que está caliente"], ["ren", "Con calor la imagen baja menos, y el contador muestra ❄️ cuando REX está enfriando"], ["tel", "El contador de FPS ya no tapa el botón L1"]] },
    { v: "0.47.0", f: "26 dic 2026", t: "Tus partidas te siguen y juegos más fluidos en el celular", m: [["tel", "Partidas al día solas: al llegar al wifi de la casa, el celular y el PC se pasan lo que jugaste"], ["ren", "RPG Maker MV y MZ: carga primero lo cercano y suelta lo lejano"], ["ren", "RPG Maker MV y MZ: volver a un mapa sin tirones, con memoria según la RAM libre"], ["ren", "Ren'Py en el celular: las imágenes aparecen sin trabar el juego"], ["tel", "Contador de FPS y temperatura en los juegos RPG y novelas del celular"], ["ren", "REX dice por qué va lento un juego de consola (calor, procesador, gráfica u otras apps) y lo arregla con un botón"], ["jue", "Controles distintos para cada juego y combinaciones de un toque en PS1, PSP y PS2"], ["jue", "Comparte en un archivo la calidad y los botones de un juego"], ["int", "REX rehace su ventana si la parte de Windows que la dibuja se cae"]] },
    { v: "0.48.0", f: "26 dic 2026", t: "Pantalla completa, potencia y mejor mando desde el celular", m: [["tel", "Mando del celular para el PC: una cruz para moverte, otra normal y 🚶 si el personaje no camina"], ["tel", "Dos cruces en los juegos del celular: una para moverte y otra normal, a tu gusto"], ["jue", "Pantalla completa, centrada o estirada para cualquier juego, con Ctrl+Alt+Enter"], ["ren", "Ventiladores, procesador y gráfica al máximo con un botón"], ["tel", "Al pasar juegos entre el celular y el PC se ve y se oye cómo viajan los archivos, en los dos equipos"], ["ren", "Unity a menor resolución ya se puede elegir"], ["int", "El desinstalador ya no se detiene si el antivirus está revisando REX"]] },
    { v: "0.49.0", f: "27 dic 2026", t: "Controles a tu gusto y motores propios de Play 1 y Play 2", m: [["jue", "Elige con qué juegas (teclado, ratón o mando) y cambia cada tecla, en consolas y juegos de PC"], ["int", "Portada, fondo y logo de cada juego solos en el PC, o los que tú pongas"], ["jue", "PS2REX: Play 2 sin BIOS con motor propio, en el celular y dentro de REX en el PC"], ["jue", "Play 1 con el motor compilado y probado por REX"], ["jue", "Bordes sin serrucho y Escalado REX en PS1, PSP y PS2"], ["jue", "Luces y sombras con rayos en PSP"], ["jue", "Texturas HD en PSP, en el celular y en el PC"], ["jue", "Consolas de píxeles más limpias en el PC"]] },
    { v: "0.50.0", f: "2 ene 2027", t: "Ray tracing, texturas, voces traducidas y menús más simples", m: [["jue", "Ray tracing en PS1, PSP y PS2: luz que rebota, sombras, lámparas y reflejos"], ["jue", "Ray tracing en juegos 3D de PC con DirectX 9 y 11"], ["jue", "REX mejora las texturas de tus juegos: Unity, Unreal, GameMaker, Godot, Ren'Py, RPG Maker MV/MZ y Tyrano"], ["jue", "Texturas mejoradas también en juegos viejos de DirectX 9"], ["jue", "Suelos y paredes nítidos vistos de lado"], ["jue", "Abrir con DirectX 11 los juegos de Unity y Unreal que usan el 12"], ["tel", "Lleva al celular las texturas mejoradas"], ["tra", "Subtítulos en español para las voces del juego, con Alt+V"], ["tra", "Doblaje con IA: una voz para cada personaje"], ["tra", "Traduce el texto dibujado en las imágenes del juego"], ["tra", "Biblioteca de traducciones: baja la que otra persona ya hizo o publica la tuya"], ["tra", "El traductor ya no se llena de repeticiones ni se queda congelado"], ["int", "Menús dentro del juego más simples e iguales en consolas, RPG y demás motores"], ["tel", "Controles más fáciles: eliges el mando viendo un dibujo, y «Volver» y «Salir» siempre a la vista"], ["jue", "Minecraft: mods, texturas y shaders con un botón"], ["tru", "Minecraft: trucos en tus mundos, con copia y Deshacer"], ["jue", "Abre juegos en .rar, .zip y .7z en el PC, y .rar partidos en el celular"], ["jue", "PS2REX en el PC a su velocidad y con el sonido arreglado"], ["ren", "RPG Maker MV y MZ: la gráfica trabaja menos en cada cuadro"], ["ren", "Ren'Py ajusta la nitidez solo si el celular no alcanza"]] },
  ];

  const CSS = `
  .rxa-cuerpo{grid-auto-rows:max-content}
  .rxh{flex-shrink:0;position:relative;border-radius:16px;background:radial-gradient(120% 140% at 50% 0%,rgba(139,123,255,.10),rgba(0,0,0,.18));border:1px solid rgba(255,255,255,.08);padding:12px 12px 10px;overflow:hidden}
  .rxh-cab{display:flex;align-items:baseline;gap:10px;flex-wrap:wrap;margin:0 2px 6px}
  .rxh-cab b{font-size:15px} .rxh-cab span{font-size:12px;opacity:.65}
  .rxh canvas{display:block;width:100%;height:230px;cursor:crosshair;touch-action:none}
  .rxh-chips{display:flex;gap:6px;flex-wrap:wrap;margin:6px 2px 4px}
  .rxh-chip{font:inherit;font-size:11.5px;color:inherit;padding:3px 9px 3px 7px;border-radius:99px;border:1px solid rgba(255,255,255,.12);background:rgba(255,255,255,.05);cursor:pointer;display:inline-flex;align-items:center;gap:5px;opacity:.85;transition:opacity .15s,background .15s}
  .rxh-chip i{width:8px;height:8px;border-radius:50%;display:inline-block}
  .rxh-chip.on{background:rgba(255,255,255,.14);opacity:1} .rxh-chip.off{opacity:.4}
  .rxh-det{margin:6px 2px 0;font-size:13px;line-height:1.45;min-height:40px}
  .rxh-det h4{margin:0 0 4px;font-size:14px} .rxh-det small{opacity:.6;font-weight:400}
  .rxh-det ul{margin:0;padding:0;list-style:none;display:grid;grid-template-columns:repeat(auto-fill,minmax(230px,1fr));gap:2px 14px}
  .rxh-det li{display:flex;gap:7px;align-items:baseline} .rxh-det li i{width:7px;height:7px;border-radius:50%;flex:none;transform:translateY(-1px)}
  .rxh-globo{position:absolute;pointer-events:none;max-width:240px;font-size:12px;padding:6px 9px;border-radius:9px;background:rgba(14,9,24,.94);border:1px solid rgba(255,255,255,.14);opacity:0;transition:opacity .12s;z-index:2}
  .rxh-globo.ver{opacity:1} .rxh-globo b{display:block}`;

  function montar(caja) {
    if (!caja || caja.querySelector(".rxh")) return null;
    if (!document.getElementById("rxh-css")) { const st = document.createElement("style"); st.id = "rxh-css"; st.textContent = CSS; document.head.append(st); }
    const total = DATOS.reduce((a, d) => a + d.m.length, 0), hechas = DATOS.filter(d => !d.futuro).reduce((a, d) => a + d.m.length, 0);
    const el = document.createElement("div"); el.className = "rxh"; el.setAttribute("data-no-traducir", "");
    el.innerHTML = `<div class="rxh-cab"><b>🧠 ${esc(tr("Cómo ha crecido REX"))}</b><span>${DATOS.filter(d => !d.futuro).length} ${esc(tr("versiones"))} · ${hechas} ${esc(tr("mejoras"))} · ${total - hechas} ${esc(tr("en camino"))}</span></div>
      <canvas aria-label="${esc(tr("Red con las mejoras de cada versión de REX"))}"></canvas>
      <div class="rxh-chips">${Object.entries(CAT).map(([k, [n, c]]) => `<button type="button" class="rxh-chip" data-cat="${k}"><i style="background:${c}"></i>${esc(tr(n))}</button>`).join("")}</div>
      <div class="rxh-det"></div><div class="rxh-globo"></div>`;
    caja.prepend(el);
    const cv = el.querySelector("canvas"), g = cv.getContext("2d"), det = el.querySelector(".rxh-det"), globo = el.querySelector(".rxh-globo");
    const reduce = () => root.matchMedia && matchMedia("(prefers-reduced-motion: reduce)").matches;
    let W = 0, H = 0, nodos = [], vers = [], filtro = null, sel = null, encima = null, t0 = 0, raf = 0, tAnt = 0, vivo = true;
    const pulsos = [], polvo = Array.from({ length: 40 }, () => ({ x: Math.random(), y: Math.random(), v: .006 + Math.random() * .014, f: Math.random() * 6.3, r: .4 + Math.random() }));

    function medir() {
      const r = cv.getBoundingClientRect(), dpr = Math.min(2, root.devicePixelRatio || 1); if (!r.width) return;
      W = r.width; H = r.height; cv.width = Math.round(W * dpr); cv.height = Math.round(H * dpr); g.setTransform(dpr, 0, 0, dpr, 0, 0);
      nodos = []; vers = [];
      const pad = 46, paso = (W - pad * 2) / (DATOS.length - 1), cy = H / 2;
      let semilla = 7; const rnd = () => (semilla = (semilla * 9301 + 49297) % 233280) / 233280; // siempre igual
      DATOS.forEach((d, i) => {
        const v = { tipo: "v", d, i, bx: pad + paso * i, by: cy + Math.sin(i * 1.3) * H * .08, r: 7 + Math.min(5, d.m.length * .7), z: 1 };
        v.x = v.bx; v.y = v.by; vers.push(v); nodos.push(v);
        const n = d.m.length, arriba = i % 2 === 0;
        d.m.forEach(([cat, txt], j) => {
          // abanico: la mitad arriba y la mitad abajo, alternando por versión
          const lado = (j % 2 === 0) === arriba ? -1 : 1, k = j >> 1, kn = Math.ceil(n / 2);
          const ang = (lado < 0 ? -Math.PI / 2 : Math.PI / 2) + (kn === 1 ? 0 : (k / (kn - 1) - .5) * 1.5) * (lado < 0 ? 1 : -1) + (rnd() - .5) * .25;
          const rad = 34 + rnd() * 30 + (k % 2) * 10;
          const f = { tipo: "f", cat, txt, v, j, bx: v.bx + Math.cos(ang) * Math.min(rad, paso * .62), by: Math.max(12, Math.min(H - 12, v.by + Math.sin(ang) * rad * 1.15)), r: 3.2 + rnd() * 1.4, z: .7 + rnd() * .5, fase: rnd() * 6.3,
            cu: (rnd() - .5) * .5, den: Array.from({ length: 3 + (rnd() * 3 | 0) }, () => [rnd() * 6.3, 3 + rnd() * 5]) };
          f.x = f.bx; f.y = f.by; nodos.push(f);
        });
      });
    }
    function colorDe(n) { return n.tipo === "v" ? "#ffffff" : CAT[n.cat][1]; }
    function aparece(n, t) { // animación de crecimiento al abrir
      if (reduce()) return 1;
      const ini = n.tipo === "v" ? n.i * .22 : n.v.i * .22 + .18 + n.j * .05; return Math.max(0, Math.min(1, (t - ini) / .45));
    }
    function mezcla(hex, a) { const h = hex.replace("#", ""); return `rgba(${parseInt(h.slice(0, 2), 16)},${parseInt(h.slice(2, 4), 16)},${parseInt(h.slice(4, 6), 16)},${Math.max(0, Math.min(1, a)).toFixed(3)})`; }
    const curva = (a, b, cu, t) => { const cx = (a.x + b.x) / 2 - (b.y - a.y) * cu, cy = (a.y + b.y) / 2 + (b.x - a.x) * cu, u = 1 - t; return [u * u * a.x + 2 * u * t * cx + t * t * b.x, u * u * a.y + 2 * u * t * cy + t * t * b.y, cx, cy]; };

    function frame(now) {
      raf = 0; if (!vivo) return;
      if (now - tAnt < 31) { raf = requestAnimationFrame(frame); return; }
      const dt = Math.min(.05, (now - (tAnt || now)) / 1000); tAnt = now; if (!t0) t0 = now;
      const t = (now - t0) / 1000, quieto = reduce();
      g.clearRect(0, 0, W, H);
      // polvo
      if (!quieto) for (const p of polvo) { p.y -= p.v * dt; p.f += dt; if (p.y < -.02) { p.y = 1.02; p.x = Math.random(); } g.fillStyle = `rgba(180,170,255,${(.07 + .05 * Math.sin(p.f)).toFixed(3)})`; g.beginPath(); g.arc(p.x * W + Math.sin(p.f * .6) * 6, p.y * H, p.r, 0, 6.283); g.fill(); }
      // flote suave
      for (const n of nodos) { const s = quieto ? 0 : (n.tipo === "v" ? 1.5 : 2.4); n.x = n.bx + Math.sin(t * .7 + (n.fase || n.i)) * s; n.y = n.by + Math.cos(t * .6 + (n.fase || n.i) * 1.3) * s; }
      // columna vertebral entre versiones
      for (let i = 0; i < vers.length - 1; i++) {
        const a = vers[i], b = vers[i + 1], ap = Math.min(aparece(a, t), aparece(b, t)), fut = b.d.futuro;
        if (!ap) continue;
        g.lineWidth = 2.2; g.strokeStyle = fut ? "rgba(255,255,255,.16)" : "rgba(190,175,255,.42)"; if (fut) g.setLineDash([5, 6]);
        const [, , cx, cy] = curva(a, b, .12, 0); g.beginPath(); g.moveTo(a.x, a.y);
        const fin = curva(a, b, .12, ap); g.quadraticCurveTo(a.x + (cx - a.x) * ap, a.y + (cy - a.y) * ap, fin[0], fin[1]); g.stroke(); g.setLineDash([]);
      }
      // ramas versión → mejora
      for (const n of nodos) {
        if (n.tipo !== "f") continue; const ap = aparece(n, t); if (!ap) continue;
        const dim = (filtro && filtro !== n.cat) || (sel && sel !== n.v) ? .25 : 1, fut = n.v.d.futuro ? .55 : 1;
        const [ex, ey, cx, cy] = curva(n.v, n, n.cu, ap);
        g.lineWidth = .9 * n.z; g.strokeStyle = mezcla(CAT[n.cat][1], .32 * dim * fut * n.z);
        g.beginPath(); g.moveTo(n.v.x, n.v.y); g.quadraticCurveTo(n.v.x + (cx - n.v.x) * ap, n.v.y + (cy - n.v.y) * ap, ex, ey); g.stroke();
      }
      // impulsos: corren por la historia de la primera a la última versión y saltan a sus mejoras
      if (!quieto && t > 1 && Math.random() < .09 && pulsos.length < 26) {
        const f = nodos.filter(n => n.tipo === "f" && (!filtro || n.cat === filtro)); const dest = f[Math.random() * f.length | 0];
        if (dest) pulsos.push({ i: dest.v.i === 0 ? -1 : 0, t: 0, dest, vel: 1.4 + Math.random() * .8 });
      }
      g.globalCompositeOperation = "lighter";
      for (let k = pulsos.length - 1; k >= 0; k--) {
        const p = pulsos[k]; p.t += dt * p.vel;
        if (p.t >= 1) { p.t = 0; if (p.i === -1) { p.dest.luz = 1; pulsos.splice(k, 1); continue; } const llega = vers[p.i + 1]; llega.luz = 1; if (llega === p.dest.v) p.i = -1; else p.i++; continue; }
        const [a, b, cu] = p.i === -1 ? [p.dest.v, p.dest, p.dest.cu] : [vers[p.i], vers[p.i + 1], .12];
        const col = p.i === -1 ? CAT[p.dest.cat][1] : "#c9bcff";
        for (let s = 0; s <= 4; s++) { const tt = p.t - s * .05; if (tt < 0) break; const [x, y] = curva(a, b, cu, tt);
          if (!s) { const gr = g.createRadialGradient(x, y, 0, x, y, 8); gr.addColorStop(0, mezcla(col, .9)); gr.addColorStop(1, mezcla(col, 0)); g.fillStyle = gr; g.fillRect(x - 8, y - 8, 16, 16); }
          else { g.fillStyle = mezcla(col, .35 * (1 - s / 5)); g.beginPath(); g.arc(x, y, 2.2 - s * .3, 0, 6.283); g.fill(); } }
      }
      // neuronas
      for (const n of nodos) {
        const ap = aparece(n, t); if (!ap) continue;
        n.luz = (n.luz || 0) * .93;
        const col = colorDe(n), fut = (n.tipo === "v" ? n.d.futuro : n.v.d.futuro);
        const dim = n.tipo === "f" ? ((filtro && filtro !== n.cat) || (sel && sel !== n.v) ? .25 : 1) : (sel && sel !== n ? .55 : 1);
        const late = fut ? .55 + .25 * Math.sin(t * 2.2 + (n.i || n.j)) : 1;
        const r = (n.r + (encima === n ? 2 : 0) + n.luz * 2) * n.z * (.4 + .6 * ap), a = dim * late * (.5 + .5 * n.z);
        const halo = n.tipo === "v" ? (fut ? "#9aa0c8" : "#a996ff") : col;
        const gr = g.createRadialGradient(n.x, n.y, 0, n.x, n.y, r * 4.2); gr.addColorStop(0, mezcla(halo, (.28 + n.luz * .4) * a)); gr.addColorStop(1, mezcla(halo, 0)); g.fillStyle = gr; g.fillRect(n.x - r * 4.2, n.y - r * 4.2, r * 8.4, r * 8.4);
        g.globalCompositeOperation = "source-over";
        if (n.den) { g.lineWidth = .8 * n.z; g.strokeStyle = mezcla(col, .3 * a); g.beginPath(); for (const [an, lg] of n.den) { const a2 = an + Math.sin(t * .5 + an) * .15; g.moveTo(n.x + Math.cos(a2) * r * .8, n.y + Math.sin(a2) * r * .8); g.lineTo(n.x + Math.cos(a2) * (r + lg), n.y + Math.sin(a2) * (r + lg)); } g.stroke(); }
        const so = g.createRadialGradient(n.x - r * .3, n.y - r * .3, r * .1, n.x, n.y, r);
        so.addColorStop(0, mezcla("#ffffff", .85 * a)); so.addColorStop(.4, mezcla(n.tipo === "v" ? halo : col, .9 * a)); so.addColorStop(1, mezcla(n.tipo === "v" ? halo : col, .45 * a));
        g.beginPath(); g.arc(n.x, n.y, r, 0, 6.283); g.fillStyle = so; g.fill();
        if (n.tipo === "v") { g.lineWidth = sel === n ? 2.4 : 1.2; g.strokeStyle = mezcla("#ffffff", (sel === n ? .9 : .35) * a); if (fut) g.setLineDash([3, 3]); g.stroke(); g.setLineDash([]);
          g.font = "600 10.5px system-ui,sans-serif"; g.textAlign = "center"; g.fillStyle = mezcla("#ffffff", .75 * Math.min(1, ap * 1.5) * (fut ? .7 : 1));
          const arriba = n.i % 2 === 0; g.fillText((n.d.futuro ? "" : "v") + n.d.v, n.x, n.y + (arriba ? r + 14 : -r - 7)); }
        g.globalCompositeOperation = "lighter";
      }
      g.globalCompositeOperation = "source-over";
      raf = requestAnimationFrame(frame);
    }

    // interacción
    const punto = e => { const r = cv.getBoundingClientRect(); return [e.clientX - r.left, e.clientY - r.top]; };
    const cerca = (x, y) => { let m = null, d = 14; for (const n of nodos) { const k = Math.hypot(n.x - x, n.y - y) - (n.tipo === "v" ? 6 : 0); if (k < d) { d = k; m = n; } } return m; };
    function verVersion(v) {
      sel = v; const d = v.d;
      det.innerHTML = `<h4>REX ${esc(d.v)} · ${esc(tr(d.t))} <small>${esc(tr(d.f))}${d.futuro ? " · " + esc(tr("aún no publicada")) : ""}</small></h4>
        <ul>${d.m.map(([c, x]) => `<li><i style="background:${CAT[c][1]}"></i>${esc(tr(x))}</li>`).join("")}</ul>`;
    }
    cv.addEventListener("pointermove", e => {
      const [x, y] = punto(e), n = cerca(x, y); encima = n;
      if (!n) { globo.classList.remove("ver"); cv.style.cursor = "crosshair"; return; }
      cv.style.cursor = "pointer";
      globo.innerHTML = n.tipo === "v" ? `<b>REX ${esc(n.d.v)} · ${esc(tr(n.d.t))}</b>${n.d.m.length} ${esc(tr("mejoras"))} · ${esc(tr(n.d.f))}` : `<b>${esc(tr(n.txt))}</b>${esc(tr(CAT[n.cat][0]))} · ${n.v.d.futuro ? "" : "v"}${esc(n.v.d.v)}`;
      const cr = cv.getBoundingClientRect(), er = el.getBoundingClientRect();
      globo.style.left = Math.min(er.width - 250, Math.max(6, x + (cr.left - er.left) + 12)) + "px"; globo.style.top = Math.max(4, y + (cr.top - er.top) - 34) + "px"; globo.classList.add("ver");
    });
    cv.addEventListener("pointerleave", () => { encima = null; globo.classList.remove("ver"); });
    cv.addEventListener("click", e => {
      const [x, y] = punto(e), n = cerca(x, y);
      if (!n) { sel = null; verVersion(vers[ultima()]); sel = null; return; }
      const v = n.tipo === "v" ? n : n.v; verVersion(v); v.luz = 1.5; if (n.tipo === "f") n.luz = 1.5;
    });
    el.querySelectorAll(".rxh-chip").forEach(b => b.onclick = () => {
      filtro = filtro === b.dataset.cat ? null : b.dataset.cat;
      el.querySelectorAll(".rxh-chip").forEach(c => { c.classList.toggle("on", c.dataset.cat === filtro); c.classList.toggle("off", !!filtro && c.dataset.cat !== filtro); });
    });
    const ultima = () => { let k = 0; DATOS.forEach((d, i) => { if (!d.futuro) k = i; }); return k; };

    const ro = root.ResizeObserver ? new ResizeObserver(medir) : null; if (ro) ro.observe(cv);
    medir(); verVersion(vers[ultima()]); sel = null;
    raf = requestAnimationFrame(frame);
    // se apaga sola cuando se cierra la ventana
    const fin = setInterval(() => { if (!el.isConnected) { vivo = false; cancelAnimationFrame(raf); ro && ro.disconnect(); clearInterval(fin); } }, 1000);
    return el;
  }

  // engancharse a la ventana de Actualizaciones sin tocar rex-actualizaciones.js
  function vigilar() {
    if (!document.body) return;
    new MutationObserver(ms => { for (const m of ms) for (const n of m.addedNodes) if (n.classList && n.classList.contains("rxa-capa")) { const c = n.querySelector(".rxa-cuerpo"); if (c) { const ls = c.querySelector(".rxa-lista"); montar(c); const h = c.querySelector(".rxh"); if (h && ls) ls.before(h); } } })
      .observe(document.body, { childList: true });
  }
  root.RexCrecimiento = { montar, datos: DATOS, version: "1.0.0" };
  if (document.readyState === "loading") document.addEventListener("DOMContentLoaded", vigilar); else vigilar();
})(window);
