# PSP de REX

Es [PPSSPP](https://github.com/hrydgard/ppsspp) (de Henrik Rydgård y colaboradores) en una versión fija, con los cambios de `parches/`. No es una PSP escrita desde cero: por eso abre los mismos juegos que PPSSPP.

- **Licencia:** PPSSPP es GPL 2.0 o posterior; REX es GPL 3.0. Se pueden publicar juntos si el código está a la vista. Aquí está: `armar.sh` dice la versión exacta y `parches/` lo que cambiamos. Hay que conservar el nombre de sus autores y no usar su logo como si fuera nuestro.
- **Armarlo:** `armar.sh <carpeta> arm64-v8a rexpsp-arm64-v8a.zip` (con `ANDROID_NDK_HOME`). Lo hace solo `.github/workflows/rexpsp.yml`.
- **Subir de versión:** cambiar `VERSION` en `armar.sh`, ver que los parches entren y correr las pruebas.
- **Medir:** `banco/` es una escena de PSP parecida a la de un juego (350 objetos, texturas que cambian, huesos y un brillo a pantalla completa).
- **Luz (`02-rayos.patch`):** rayos (`rex_luz`), reflejos en el piso (`rex_reflejos`), detalle (`rex_detalle`) y texturas finas de cerca (`rex_texturas`). No es ray tracing completo: los rayos solo ven lo que ya está en pantalla. Se ponen sobre el mundo 3D justo antes de que el juego dibuje sus marcadores. `python3 banco/cuarto.py cuarto.elf` crea un cuarto de prueba para mirarlos.

Lo que REX le pone por fuera (Vulkan u OpenGL, nitidez, colores, imágenes intermedias, trucos, partidas) está en `android/rex-movil/ps1`, en Rust.
