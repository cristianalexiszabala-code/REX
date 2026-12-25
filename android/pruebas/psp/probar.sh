#!/bin/bash
# PPSSPP de verdad en un Android emulado, con el programa de prueba, y los trucos en vivo desde aquí. Firmado: CAZU
set -x
MAL=0
. android/pruebas/psp/abrir.sh
# El puerto lo elige PPSSPP: el que escucha con su usuario.
adb shell cat /proc/net/tcp /proc/net/tcp6 | awk -v u="$U" '$4=="0A" && $8==u {split($2,a,":"); print a[length(a)]}' | sort -u | tee /tmp/puertos
[ -s /tmp/puertos ] || { echo "::error::PPSSPP no abrió su depurador"; MAL=1; }
for h in $(cat /tmp/puertos); do
  n=$((16#$h)); adb forward tcp:$n tcp:$n
  android/rex-movil/ps1/target/debug/examples/vivo psp $n && B=1
done
[ -n "$B" ] || MAL=1
adb exec-out screencap -p > /tmp/c/2_truco.png
adb shell cat $E/PSP/SYSTEM/ppsspp.ini | grep -E 'Remote|EnableCheats'
adb logcat -d | grep -iE 'ppsspp|FATAL' | tail -30
exit $MAL
