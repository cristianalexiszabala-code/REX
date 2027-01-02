# PSP de REX

Es [PPSSPP](https://github.com/hrydgard/ppsspp) (de Henrik Rydgård y colaboradores) en una versión fija, con los cambios de `parches/`. No es una PSP escrita desde cero: por eso abre los mismos juegos que PPSSPP.

- **Licencia:** PPSSPP es GPL 2.0 o posterior; REX es GPL 3.0. Se pueden publicar juntos si el código está a la vista. Aquí está: `armar.sh` dice la versión exacta y `parches/` lo que cambiamos. Hay que conservar el nombre de sus autores y no usar su logo como si fuera nuestro.
- **Armarlo:** `armar.sh <carpeta> arm64-v8a rexpsp-arm64-v8a.zip` (con `ANDROID_NDK_HOME`). Lo hace solo `.github/workflows/rexpsp.yml`.
- **Subir de versión:** cambiar `VERSION` en `armar.sh`, ver que los parches entren y correr las pruebas.
- **Medir:** `banco/` es una escena de PSP parecida a la de un juego (350 objetos, texturas que cambian, huesos y un brillo a pantalla completa).
- **Luz (`02-rayos.patch`):** rayos (`rex_luz`), reflejos en el piso (`rex_reflejos`), detalle (`rex_detalle`) y texturas finas de cerca (`rex_texturas`). Los niveles 1 a 3 solo ven lo que ya está en pantalla. Los niveles 4 y 5 son ray tracing de verdad (el árbol y los sombreadores están en `android/luz`, compartidos con PS2REX): `GPU/Common/RexScene.h` guarda los triángulos que dibuja el juego (máximo 40 000 por cuadro), los ordena en un árbol y el sombreador traza contra ellos la luz rebotada, los reflejos (con las texturas a 32x32), la sombra del sol (también de hojas y rejas), el sol que entra por las ventanas y los rayos que se ven en el aire; cada cuadro se suma a los anteriores para quitar el ruido. Si el juego no da triángulos o la gráfica es muy vieja, vuelve solo al nivel 3. Se ponen sobre el mundo 3D justo antes de que el juego dibuje sus marcadores. `python3 banco/cuarto.py cuarto.elf` crea un cuarto de prueba para mirarlos.

Lo que REX le pone por fuera (Vulkan u OpenGL, nitidez, colores, imágenes intermedias, trucos, partidas) está en `android/rex-movil/ps1`, en Rust.
