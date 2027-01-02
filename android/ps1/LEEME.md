# PS1 de REX

[PCSX ReARMed](https://github.com/libretro/pcsx_rearmed) (notaz y colaboradores; GPL 2.0 o posterior), compilado por REX en una versión fija con `armar.sh`. **No pide BIOS.** Así la gente baja la versión que probamos y no la que libretro cambia cada día. Si la nuestra no se puede bajar, REX usa la de libretro.

Conserva el nombre `pcsx_rearmed_libretro…`, así comparte partidas, ajustes y trucos con lo ya instalado. `.github/workflows/rexps1.yml` lo compila para el celular y Windows, lo juega en Windows (`pruebas/emuladores/jugar.py … ps1`) y lo sube a la Release.

## Qué añade `parches/01-luz.patch`

Luces, sombras y reflejos con rayos, con las mismas opciones que PSREX y PS2REX: `pcsx_rearmed_rex_luz` (0 a 5; 4 y 5 son ray tracing con los triángulos del juego), `…_rex_reflejos` y `…_rex_detalle`. La PS1 no tiene profundidad: `rex/rex_luz.cpp` apunta a qué distancia estaba cada punto que calcula el GTE, la busca cuando ese punto llega al dibujante y repite los dibujos en OpenGL solo para saber qué tan lejos quedó cada punto de la imagen. Los rayos son los de `android/luz/`. El motor sigue dibujando sin la gráfica; REX llama a `retro_rex_luz` con la suya puesta (`subir`, grafica.rs). Lo plano que va encima del 3D no cambia. Apagado, no hace nada.

`banco/cuarto.py <salida.exe>` arma el cuarto de prueba. Al cambiar algo de aquí, subir `PS1_V` (ps1.rs) y `version_de` (emu_juego.rs). No sirve en juegos que calculan sus puntos sin el GTE o los cambian después; falta verlo en juegos comerciales.
