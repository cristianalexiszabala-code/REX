# PS2 de REX

En construcción. Dos motores libres, los dos dentro de REX (`android/rex-movil/ps1`, en Rust):

- **[Play!](https://github.com/jpd002/Play-)** (Jean-Philip Desjardins, BSD): el de hoy. No pide BIOS y abre menos juegos.
- **[PCSX2](https://github.com/PCSX2/pcsx2)** con la entrada de libretro de [PCEE2](https://github.com/WizzardSK/pcee2-libretro) (GPL 3.0 o posterior): abre muchos más y pide la BIOS de la Play 2 de cada quien. Se reconoce por el nombre del archivo (`rexps2_…` o `pcee2_…`). REX no trae ni busca BIOS.

`banco/` es un arranque libre hecho por nosotros para probar el segundo sin la BIOS de Sony (`armar.py <salida.bin>`, va en `bios/pcsx2/bios`). Solo pinta una escena y cuenta cuadros: no abre juegos.
