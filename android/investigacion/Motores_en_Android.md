# Motores de PC en Android para REX (informe corto)

Para el hilo de REX Android. 16 de diciembre de 2026. Las licencias las comprobé en el archivo LICENSE/COPYING de cada repositorio. El rendimiento es una **estimación** (no probé en un teléfono).

## La mejor referencia: Tyranor Next (GPL-3.0, compatible con REX)

[SIRENA-Core/Tyranor-Next](https://github.com/SIRENA-Core/Tyranor-Next) es un lanzador **de código abierto** para Android que hace justo lo que quiere Qol: detecta el motor y lo abre con su runtime. Como es GPL-3.0, igual que REX, **se puede estudiar y reutilizar su código** citándolo. Su arquitectura:
- **Runtimes nativos dentro de la app** (`.so`, solo arm64-v8a): Kirikiri (Kirikiroid2 / krkrsdl3), ONScripter, Artemis, Siglus (`siglus_rs`), System3.x/4 (AliceSoft: xsystem35 / xsystem4), BGI y otros.
- **Runtime web interno** (WebView) para RPG Maker MV/MZ, TyranoBuilder y juegos HTML.
- **"APK módulo" externos** para lo pesado: RPG Maker XP/VX/VX Ace (módulo RPGM basado en mkxp-z), Ren'Py (un APK por versión: 7.7.1, 8.5.x, 8.6), EasyRPG (2000/2003), Godot 3/4, y **Winlator** para PC "genérico" y CatSystem2.
- Android 8+ y acceso al almacenamiento por SAF (Android 11+: "acceso a todos los archivos" para los motores que leen directo).
- Su tabla de detección (archivos típicos por motor) sirve para el detector de REX en Android.

**Recomendación:** copiar ese modelo. Los motores web (MV/MZ, Tyrano y HTML) van dentro de REX con el WebView de Tauri. Los nativos pequeños van como `.so` en el mismo APK. Los grandes (Ren'Py, RGSS) van como APK módulo aparte, abiertos con un `Intent`.

## Por motor

| Motor | Proyecto que lo corre en Android | Licencia | ¿Dentro de Tauri 2? | Gama media (estimado) |
|---|---|---|---|---|
| **RPG Maker 2000/2003** | [EasyRPG Player](https://github.com/EasyRPG/Player), que tiene app oficial de Android | GPL-3.0 | Como app/APK aparte (lo más fácil), o su `.so` en una `Activity` SDL propia dentro del APK | ✅ Muy fluido |
| **RPG Maker XP / VX / VX Ace** | [mkxp-z](https://github.com/mkxp-z/mkxp-z) (reimplementa RGSS con Ruby + SDL2), con forks para Android; Tyranor usa un "módulo RPGM" | GPL-2.0 o posterior (compatible con GPL-3) | APK módulo aparte. Es SDL + Ruby, con su propia `Activity`; no cabe dentro del WebView. | 🟡 Bien en la mayoría. Los juegos con scripts que llaman `Win32API` (Pokémon Essentials, menús raros) fallan o necesitan parches. |
| **Ren'Py** | Ren'Py oficial para Android (RAPT); runtimes por versión como los APK de Tyranor y [renpy-android-runtime](https://github.com/t-satoru-Studio/renpy-android-runtime) | Ren'Py: MIT en su mayoría (algunas partes LGPL) | APK módulo aparte, **uno por cada versión grande de Ren'Py**, porque el juego trae sus `.rpyc` compilados para su versión | ✅ Bien (son novelas visuales) |
| **Wolf RPG** | ❌ **No hay un runtime abierto para Android.** JoiPlay y Tyranor no lo listan. | — | Solo con Winlator (Wine + Box64), y es pesado | ❌ Malo o inestable |
| **TyranoBuilder / TyranoScript** | Es HTML5: el mismo WebView que MV/MZ (Tyranor y JoiPlay lo hacen así) | — | ✅ **Dentro de Tauri**, como MV/MZ | ✅ Bien |
| **Kirikiri / KAG** | [krkr2](https://github.com/frelixir/krkr2), MIT, con builds para Android arm64 y x86_64 (fork de 2468785842/krkr2); Kirikiroid2 (licencia de Kirikiri, tipo BSD); [krkrsdl2](https://github.com/krkrsdl2/krkrsdl2), MIT, que no tiene build de Android | MIT / tipo BSD | `.so` dentro del APK con una `Activity` propia | ✅ Bien; algunos plugins `.dll` de Windows del juego no existen en Android |
| **Unity** | ❌ No: el juego está compilado para Windows x86. Solo con Winlator. | — | No | ❌ Muy pesado, salvo juegos 2D simples |
| **AliceSoft** (lo que ya usa REX) | xsystem4 / xsystem35 (en Tyranor) | GPL-2.0 | `.so` | ✅ |
| **Godot** | Exportación de Godot para Android (un runtime por versión) | MIT | APK módulo | 🟡 |

**Integración en Tauri 2:** Tauri Android genera un proyecto Gradle (`src-tauri/gen/android`). Ahí se pueden añadir **más `Activity`** (por ejemplo, la `SDLActivity` de EasyRPG o krkr2) y sus `.so` en `jniLibs/arm64-v8a`. REX las abre desde un plugin de Tauri en Kotlin con un `Intent`. Los motores no se pueden "meter" dentro del WebView; se abren en su propia pantalla y al salir se vuelve a REX.

## Controles táctiles y guardados (JoiPlay, Maldives, Tyranor)

- JoiPlay y Maldives Player son **cerrados**; solo se sabe lo que muestran. JoiPlay tiene un **mando en pantalla configurable** por juego ([SourceForge](https://sourceforge.net/app/joiplay/android/)). Maldives (MV/MZ) usa toques directos, porque MV/MZ ya aceptan toque nativo.
- Patrón común, recomendado para REX:
  1. **RPG Maker MV/MZ y Tyrano:** ya entienden el toque (tocar = clic, dos dedos = cancelar/menú en MV/MZ). Añadir solo un botón flotante de "Menú/Cancelar" y otro de "Avance rápido".
  2. **RGSS, EasyRPG, Kirikiri y Ren'Py:** una **capa de mando virtual** encima (cruceta, A/B, menú) que manda eventos de teclado o SDL (flechas, Z/Enter, X/Esc). Debe poder moverse y cambiar de tamaño por juego, y guardarse en el perfil. EasyRPG y Ren'Py ya traen gestos propios.
  3. Soporte de **mando físico** Bluetooth: SDL y el WebView (Gamepad API) ya lo reciben.
- **Guardados:** se guardan **dentro de la carpeta del juego** en el almacenamiento compartido (`save/`, `www/save/`, `Save*.rvdata2`) cuando hay permiso, para que se puedan copiar entre PC y teléfono. Si no hay permiso, en la carpeta privada de la app, con un botón "Exportar/Importar guardados". REX debería **sincronizar con el PC** (los formatos son los mismos en ambos lados).

## RPG Maker MV/MZ en el WebView de Android: problemas y parches

| Problema | Por qué | Parche habitual |
|---|---|---|
| **Guardados con `require('fs')`** | MV/MZ guardan con `fs` de Node solo si detectan NW.js (`Utils.isNwjs()`). En un navegador usan `localStorage` (MV) o `localforage`/IndexedDB (MZ). | Asegurar que `isNwjs()` sea `false` (no definir `require` ni `process`). Mejor aún: un **shim de `StorageManager`** que guarde con el plugin `fs` de Tauri en la carpeta `save/` del juego, con el mismo formato que en PC (MV: LZString Base64; MZ: zlib). Así no se pierde nada si se borra la caché del WebView. |
| **Plugins que usan `require('fs')`, `require('path')` o `nw.gui`** | Solo existen en NW.js | Inyectar antes de `main.js` un **`require` falso** con mínimos: `fs.existsSync`, `readFileSync` y `writeFileSync` contra el plugin de Tauri, `path.join`/`dirname`, y `nw.gui` como objeto vacío. Registrar en la consola de REX qué plugin lo pidió. |
| **Archivos cifrados `.rpgmvp/.rpgmvo/.rpgmvm` (MV) y `.png_/.ogg_/.m4a_` (MZ)** | El juego los descifra él mismo en JS (`Decrypter`, XHR con `arraybuffer`, clave en `System.json` → `encryptionKey`). Funciona en el WebView **si el XHR a archivos locales está permitido**. | Servir el juego por el protocolo propio de Tauri (`asset://`/`tauri://`, nunca `file://`) para que el XHR funcione. Si algo falla, descifrar al importar con [`rpgm-asset-decrypter-lib`](https://crates.io/crates/rpgm-asset-decrypter-lib) (WTFPL). |
| **Audio `.ogg` / `.m4a`** | El WebView de Android (Chromium) reproduce Ogg Vorbis y AAC. MV prefiere `.ogg` en Android; algunos juegos traen solo `.m4a` o solo `.ogg`. | Comprobar con `canPlayType`. Si el juego trae solo uno, MV/MZ ya eligen bien. El problema real es que **el audio no suena hasta el primer toque** (política de reproducción automática): reanudar el `AudioContext` en el primer toque o configurar `setMediaPlaybackRequiresUserGesture(false)` en el WebView. |
| **Rendimiento WebGL** | Juegos con muchos plugins o efectos van lentos | Forzar la escala de pantalla del juego (MV: `SceneManager._screenWidth`) a la resolución nativa del juego, sin escalar a la del teléfono. Desactivar los plugins de "pantalla completa" de NW.js. |
| **Mayúsculas en nombres de archivo** | En Windows da igual; en Android las mayúsculas importan, y los juegos tienen errores ("Actor1.png" frente a "actor1.png") | Al importar, crear un índice de nombres sin distinguir mayúsculas y redirigir las peticiones que fallen. Tyranor y JoiPlay hacen algo parecido. |
| **Ventanas o diálogos de NW.js** (`window.open`, `prompt`) | No existen igual | Desactivarlos con el shim |

— CAZU (hilo de investigación de REX)
