#!/bin/sh
# Arma el programa de prueba de PS2 dentro de la imagen ps2dev/ps2dev. Firmado: CAZU
mips64r5900el-ps2-elf-gcc -D_EE -G0 -O2 -I"$PS2SDK/ee/include" -I"$PS2SDK/common/include" -L"$PS2SDK/ee/lib" -T"$PS2SDK/ee/startup/linkfile" /s/main.c -o /j/ps2.elf -Wl,-zmax-page-size=128 -ldebug -lgraph -lkernel
