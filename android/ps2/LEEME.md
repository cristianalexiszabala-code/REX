# PS2 de REX

Dos motores libres, los dos dentro de REX (`android/rex-movil/ps1`, en Rust). Se reconocen por el nombre del archivo:

- **`rexps2_…`: [Play!](https://github.com/jpd002/Play-)** (Jean-Philip Desjardins, BSD) en una versión fija, compilado aquí con nuestros cambios. **No pide BIOS.** `play_…` es el mismo como lo publica libretro, sin los cambios: REX le hace varios desde afuera (`enganche.rs`).
- **`pcee2_…`: [PCSX2](https://github.com/PCSX2/pcsx2)** con la entrada de libretro de [PCEE2](https://github.com/WizzardSK/pcee2-libretro) (GPL 3.0 o posterior): abre muchos más y pide la BIOS de la Play 2 de cada quien. REX no trae ni busca BIOS. Todavía no se ofrece en la app.

`armar.sh <carpeta> <arm64-v8a|x86_64|linux|windows> <salida>` compila el nuestro; `.github/workflows/rexps2.yml` lo hace para el celular y Windows y lo sube a la Release.

## Qué cambia `parches/01-rex.patch`

- El disco se lee por donde lo entrega REX (`GET_VFS_INTERFACE`): sin trucos con el sistema, y por eso también en Windows.
- Un disco dañado o un error a mitad del juego avisan la causa y cierran el juego; antes se cerraba REX entero.
- `retro_run` vuelve en 40 ms aunque el juego esté cargando sin tocar la imagen.
- La segunda capa de los discos grandes se busca donde dice el disco, sin leerlo entero.
- Guardar y cargar un momento detiene antes la máquina (ya no se esperan 150 ms). Abre los momentos del otro.
- Sonido en fila, arreglos por juego adentro, idioma, pantalla ancha y velocidad del procesador como opciones.
- Las partidas siguen en la misma carpeta (`REX_PS2_DATOS`).

## Qué añade `parches/02-luz.patch`

Luces, sombras y reflejos con rayos, con las mismas opciones que en PSREX: `play_rex_luz` (0 a 5; 4 y 5 son ray tracing con los triángulos del juego), `play_rex_reflejos` y `play_rex_detalle`. Lo que comparten los dos motores está en `android/luz/` y `armar.sh` lo copia antes de los parches. La PS2 solo entrega triángulos ya puestos en la pantalla: `RexLuzGL.h` deduce de ahí la distancia, el piso y cómo se movió la cámara. La luz se pone antes del primer dibujo plano, para no tocar los marcadores. Al cambiarlo, subir `PS2REX_V` (ps1.rs y emu_juego.rs). Medido en Linux sin tarjeta gráfica; falta verlo en juegos comerciales.

## Probar

`banco/cuarto.py <carpeta>` y `banco/disco.py <salida.iso> <carpeta>` arman el cuarto de prueba de los rayos sin ps2dev.

`banco/disco.py <salida.iso>` arma el disco de un juego libre nuestro (`juego.c`; `juego.sh` lo compila con ps2dev; lo compilado está en `banco/juego/`, con el sonido de [ps2sdk](https://github.com/ps2dev/ps2sdk), licencia AFL 2.0). `examples/correr.rs` lo juega sin pantalla: `MARCA=123d30` enseña cuadros, sectores leídos, vueltas libres del procesador, fallos y sonido. En Linux sin pantalla hace falta `EGL_PLATFORM=surfaceless` y `LD_PRELOAD=libstdc++.so.6`.

`banco/arranque.s` y `armar.py` son un arranque libre para probar PCSX2 sin la BIOS de Sony (va en `bios/pcsx2/bios`). No abre juegos.
