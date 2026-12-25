#!/bin/bash
# PPSSPP de verdad en un Android emulado, con el programa de prueba, y los trucos en vivo desde aquí. Firmado: CAZU
set -x
P=org.ppsspp.ppsspp; mkdir -p /tmp/c; MAL=0
adb root; sleep 3; adb wait-for-device
adb install -r -g /tmp/j/ppsspp.apk || exit 1
# Una primera vez para que cree sus carpetas.
adb shell monkey -p $P 1 > /dev/null; sleep 6; adb exec-out screencap -p > /tmp/c/0_primera.png; adb shell am force-stop $P
U=$(adb shell stat -c %u /data/data/$P | tr -d '\r'); E=/storage/emulated/0/Android/data/$P/files
adb shell "mkdir -p $E/PSP/SYSTEM /data/data/$P/files; echo -n $E > /data/data/$P/files/memstick_dir.txt; chown -R $U:$U /data/data/$P/files; restorecon -R /data/data/$P/files"
printf '[General]\nRemoteDebuggerOnStartup = True\nFirstRun = False\n' > /tmp/ppsspp.ini
adb push /tmp/ppsspp.ini $E/PSP/SYSTEM/ppsspp.ini; adb push android/pruebas/psp/EBOOT.PBP $E/EBOOT.PBP
adb shell "chown -R $U /data/media/0/Android/data/$P"
# Lo puesto por adb lleva otra etiqueta y la app no puede leerlo.
adb shell "chcon -R $(adb shell ls -dZ /data/media/0/Download | cut -d" " -f1) /data/media/0/Android/data/$P; ls -lZ $E /data/media/0/Android/data/$P/files"
adb logcat -c
adb shell am start -W -a android.intent.action.VIEW -d "file://$E/EBOOT.PBP" -t application/octet-stream -n $P/.PpssppActivity
sleep 15; adb exec-out screencap -p > /tmp/c/1_juego.png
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
