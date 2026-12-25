#!/bin/bash
# PSP dentro de REX, sin PPSSPP instalado: abre el programa de prueba, busca la «vida» y la deja fija.
# Necesita /tmp/j/psp.so (núcleo x86_64) y /tmp/j/sis/PPSSPP. Firmado: CAZU
set -x
P=com.cazu.rex.movil; D=/data/data/$P/psp; mkdir -p /tmp/c
adb root; sleep 3; adb wait-for-device; adb shell input keyevent HOME
U=$(adb shell stat -c %u /data/data/$P | tr -d '\r')
# El mismo cambio que hace REX al bajarlo (rex_ps1::nucleo::preparar_psp).
python3 -c "
b=open('/tmp/j/psp.so','rb').read(); assert b.count(b'\0ppsspp.ini\0')==1
open('/tmp/j/psp.so','wb').write(b.replace(b'\0ppsspp.ini\0',b'\0dev/fd/999\0'))"
adb shell mkdir -p $D/bios $D/juego
adb push /tmp/j/psp.so $D/ppsspp_libretro_android.so; adb push /tmp/j/sis/PPSSPP $D/bios/ > /dev/null; adb push android/pruebas/psp/EBOOT.PBP $D/juego/juego.pbp
echo > /tmp/vacio; adb push /tmp/vacio $D/ppsspp.ini
adb shell "chown -R $U:$U $D; restorecon -R $D"
J="{\"consola\":\"psp\",\"nucleo\":\"$D/ppsspp_libretro_android.so\",\"datos\":\"$D\",\"id\":\"prueba\",\"titulo\":\"Prueba de PSP\",\"serie\":\"ULUS10537\",\"principal\":\"juego.pbp\",\"calidad\":\"ahorro\",\"ajustes\":{},\"archivos\":[{\"nombre\":\"juego.pbp\",\"uri\":\"file://$D/juego/juego.pbp\"}]}"
adb shell "inotifyd - $D/ppsspp.ini:a" > /tmp/c/ini.txt & 
foto() { adb exec-out screencap -p > /tmp/c/d$1.png; }
ver() { adb shell uiautomator dump /sdcard/u.xml > /dev/null; adb shell cat /sdcard/u.xml; }
tocar() {
  local xy; xy=$(ver | grep -oP "text=\"[^\"]*$1[^\"]*\"[^>]*bounds=\"\K[^\"]+" | head -1 | tr -c '0-9\n' ' ' | awk '{print int(($1+$3)/2), int(($2+$4)/2)}')
  [ -n "$xy" ] || { echo "::error::No encuentro «$1»"; MAL=1; return 1; }; adb shell input tap $xy; sleep 2; }
adb logcat -c
adb shell "am start -W -n $P/$P.RexPs1 --es pedido '$J'"; sleep 25; foto 1_juego
T=$(adb shell wm size | grep -oE '[0-9]+x[0-9]+' | tail -1); A=${T%x*}; L=${T#*x}; [ "$A" -gt "$L" ] && { x=$A; A=$L; L=$x; }
adb shell input tap $((L/2 + A*75/1000)) $((A*7/100)); sleep 12; foto 2_trucos
tocar "Vida infinita"; foto 3_buscar
tocar "No veo el número"; adb shell input keyevent BACK; sleep 3; foto 4_letrero
for i in 1 2 3; do tocar "cuando cambie" || break; tocar "Bajó"; ver | grep -q "Dejar fijo" && break; adb shell input keyevent BACK; sleep 3; done
foto 5_encontrado; tocar "Dejar fijo"; sleep 2; foto 6_fijo
adb shell input keyevent BACK; sleep 3; foto 7_infinita
adb shell input keyevent BACK; sleep 2; tocar "Rendimiento"; foto 8_ajustes; tocar "Partida"; tocar "Guardar"; foto 9_partida; tocar "Salir"; sleep 6
adb shell ls -lR $D/rapidas $D/nucleo | head -40
grep -q a /tmp/c/ini.txt || echo "::warning::El núcleo no leyó ppsspp.ini"
adb shell ls $D/rapidas/prueba | grep -q 0.estado || { echo "::error::No guardó al salir"; MAL=1; }
adb logcat -d | grep -E "FATAL|AndroidRuntime|DEBUG  |rex|$P" | tail -60
adb logcat -d | grep -E "FATAL EXCEPTION|Fatal signal" && MAL=1
exit ${MAL:-0}
