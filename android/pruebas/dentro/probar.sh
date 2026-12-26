#!/bin/bash
# probar.sh psp|ps2 <juego>: PSP o PS2 dentro de REX, sin otro emulador instalado. Abre el programa de prueba,
# busca la «vida» y la deja fija. Necesita /tmp/j/$1.so (núcleo x86_64) y, en PSP, /tmp/j/sis/PPSSPP. Firmado: CAZU
set -x
C=$1; J=juego.${2##*.}; [ $C = psp ] && { N=ppsspp; S=PRUE00001; } || { N=play; S=PRUE-00002_0; }
P=com.cazu.rex.movil; D=/data/data/$P/$C; mkdir -p /tmp/c
adb root; sleep 3; adb wait-for-device; adb shell am force-stop com.cazu.rex.movil; adb shell input keyevent HOME
U=$(adb shell stat -c %u /data/data/$P | tr -d '\r')
# El mismo cambio que hace REX al bajarlo (rex_ps1::nucleo::preparar_psp).
[ $C = psp ] && python3 -c "
b=open('/tmp/j/psp.so','rb').read(); assert b.count(b'\0ppsspp.ini\0')==1
open('/tmp/j/psp.so','wb').write(b.replace(b'\0ppsspp.ini\0',b'\0dev/fd/999\0'))"
adb shell mkdir -p $D/bios $D/juego
adb push /tmp/j/$C.so $D/${N}_libretro_android.so; [ $C = psp ] && adb push /tmp/j/sis/PPSSPP $D/bios/ > /dev/null; adb push "$2" $D/juego/$J
echo > /tmp/vacio; adb push /tmp/vacio $D/ppsspp.ini
adb shell "chown -R $U:$U $D; restorecon -R $D"
E="{\"consola\":\"$C\",\"nucleo\":\"$D/${N}_libretro_android.so\",\"datos\":\"$D\",\"id\":\"prueba\",\"titulo\":\"Prueba de $C\",\"serie\":\"$S\",\"principal\":\"$J\",\"calidad\":\"ahorro\",\"ajustes\":{},\"archivos\":[{\"nombre\":\"$J\",\"uri\":\"file://$D/juego/$J\"}]}"
adb shell "inotifyd - $D/ppsspp.ini:a" > /tmp/c/ini.txt & 
foto() { adb exec-out screencap -p > /tmp/c/$C$1.png; }
ver() { adb shell uiautomator dump /sdcard/u.xml > /dev/null; adb shell cat /sdcard/u.xml; }
tocar() {
  local xy; xy=$(ver | grep -oP "text=\"[^\"]*$1[^\"]*\"[^>]*bounds=\"\K[^\"]+" | head -1 | tr -c '0-9\n' ' ' | awk '{print int(($1+$3)/2), int(($2+$4)/2)}')
  # Puede estar más abajo: se corre la hoja.
  for k in 1 2 3; do [ -n "$xy" ] && break; adb shell input swipe $((L*6/10)) $((A*8/10)) $((L*6/10)) $((A*3/10)) 400; sleep 1
    xy=$(ver | grep -oP "text=\"[^\"]*$1[^\"]*\"[^>]*bounds=\"\K[^\"]+" | head -1 | tr -c '0-9\n' ' ' | awk '{print int(($1+$3)/2), int(($2+$4)/2)}'); done
  [ -n "$xy" ] || { echo "::error::No encuentro «$1»"; MAL=1; return 1; }; adb shell input tap $xy; sleep 2; }
adb logcat -c
adb shell "am start -W -n $P/$P.RexPs1 --es pedido '$E'"; sleep 25; foto 1_juego
# Una llamada: al volver, el juego espera a la persona.
adb shell input keyevent HOME; sleep 4; adb shell "am start -W -n $P/$P.RexPs1 --activity-reorder-to-front"; sleep 3; foto 1b_vuelve; tocar "Toca para seguir"
# Con el juego abierto, el icono de REX trae el juego; no lo cierra.
if [ $C = psp ]; then
  R=$(adb shell pidof $P:ps1); adb shell input keyevent HOME; sleep 2; adb shell am start -a android.settings.SETTINGS; sleep 4; adb shell input keyevent HOME; sleep 2
  adb shell "am start -W -a android.intent.action.MAIN -c android.intent.category.LAUNCHER -n $P/.MainActivity"; sleep 15; foto 1c_icono
  adb shell dumpsys activity activities | grep -E "ResumedActivity" ; adb shell dumpsys activity activities | grep -E "mResumedActivity|topResumedActivity" | grep -q RexPs1 && [ "$R" = "$(adb shell pidof $P:ps1)" ] || { echo "::error::El icono de REX cerró el juego"; MAL=1; }
  tocar "Toca para seguir"
fi
T=$(adb shell wm size | grep -oE '[0-9]+x[0-9]+' | tail -1); A=${T%x*}; L=${T#*x}; [ "$A" -gt "$L" ] && { x=$A; A=$L; L=$x; }
adb shell input tap $((L/2 + A*75/1000)) $((A*7/100)); sleep 12; foto 2_trucos
tocar "❤️ Vida infinita"; sleep 6; foto 3_buscar
tocar "No veo el número .es una barra"; adb shell input keyevent BACK; sleep 3; foto 4_letrero
for i in 1 2 3; do tocar "cuando cambie" || break; ver | grep -q "Dejar fijo" && break; tocar "Bajó"; sleep 2; ver | grep -q "Dejar fijo" && break; adb shell input keyevent BACK; sleep 3; done
foto 5_encontrado; tocar "Dejar fijo"; sleep 2; foto 6_fijo
adb shell input keyevent BACK; sleep 3; foto 7_infinita
adb shell input keyevent BACK; sleep 2; tocar "Rendimiento"; foto 8_ajustes
# Imágenes intermedias: que la gráfica las acepte y el juego siga ahí.
tocar "Más de 60 FPS"; foto 8b_medias; adb shell input keyevent BACK; sleep 12; foto 8c_con_medias; adb shell input keyevent BACK; sleep 2; tocar "Rendimiento"
tocar "más detallado"; sleep 4; foto 8d_detalle; sleep 50; foto 8e_detallado; adb shell input keyevent BACK; sleep 2
adb logcat -d -s rex rex-ps1 | grep -E "programa de la gráfica|no aceptó|no pude mostrar" && { echo "::error::La gráfica no aceptó la nitidez o las imágenes intermedias"; MAL=1; }
tocar "Partida"; tocar "Guardar"; foto 9_partida
# Con calor (Android lo finge) el juego no debe perder imágenes: solo sale el aviso y ❄️ en el contador.
adb shell cmd thermalservice override-status 3; adb shell input keyevent BACK; sleep 6; foto 9a_calor; adb shell cmd thermalservice reset; adb shell input keyevent BACK; sleep 2
# Controles solo para este juego y una combinación de plantilla, que se vea en la pantalla.
tocar "Controles"; tocar "solo para este juego"; foto 9b_propios; tocar "Crear una combinación"; tocar "Dos botones a la vez"; tocar "Guardar"; tocar "Listo"; foto 9c_combo
ver | grep -q "✕+○" || { echo "::error::No quedó la combinación"; MAL=1; }
adb shell input keyevent BACK; sleep 3; foto 9d_combo_en_pantalla; adb shell input keyevent BACK; sleep 2
tocar "Rendimiento"; tocar "Buscar lo mejor"; sleep 4; foto 10_buscando; sleep 45; foto 11_mejor; adb shell input keyevent BACK; sleep 2; tocar "Salir"; sleep 6
adb shell ls -lR $D/rapidas $D/nucleo | head -60
[ $C != psp ] || grep -q a /tmp/c/ini.txt || echo "::warning::El núcleo no leyó ppsspp.ini"
adb shell ls $D/rapidas/prueba | grep -q 0.estado || { echo "::error::No guardó al salir"; MAL=1; }
# «Abrir con REX»: un .rar de las descargas, como lo entrega el navegador.
if [ $C = psp ]; then
  python3 "$(dirname "$0")/rar.py" "$2" /tmp/JuegoDePrueba.rar 1234
  adb push /tmp/JuegoDePrueba.rar /sdcard/Download/
  adb shell content call --uri content://media --method scan_volume --arg external_primary; sleep 5
  I=$(adb shell "content query --uri content://media/external/file --projection _id:_display_name" | grep JuegoDePrueba | grep -oP '_id=\K[0-9]+' | head -1)
  adb shell am force-stop $P
  adb shell "su 2000 am start -W -a android.intent.action.VIEW -t application/vnd.rar -d content://media/external/file/$I --grant-read-uri-permission -p $P"
  for k in 1 2 3 4 5 6 7 8 9; do sleep 6; ver | grep -q "JuegoDePrueba" && break; done; foto 12_abrir_con
  if ver | grep -q "JuegoDePrueba"; then tocar "Abrirlo"; sleep 8; foto 12b_clave
    # Primero una clave mala y después la buena.
    ver | grep -q "Este archivo tiene clave" || { echo "::error::No pidió la clave"; MAL=1; }
    adb shell input text 999; adb shell input keyevent ENTER; sleep 6; foto 12c_mala
    ver | grep -q "Esa clave no abre" || { echo "::error::No dijo que la clave era mala"; MAL=1; }
    adb shell input text 1234; adb shell input keyevent ENTER; sleep 15; foto 13_abierto
    # Como lo hace la persona: «Jugar» en la ficha, no `am start`.
    peso() { for p in $(adb shell "ps -A -o PID,NAME" | tr -d '\r' | awk -v p=$P '$2==p || $2 ~ /webview.*sandboxed/ {print $1}'); do adb shell cat /proc/$p/smaps_rollup | awk '/^Pss:/{print $2}'; done | awk '{s+=$1} END{print int(s/1024)}'; }
    echo "::notice::REX abierto, antes de jugar: $(peso) MB"
    for k in 1 2 3; do tocar "▶ Jugar"; sleep 12; adb shell dumpsys activity activities | grep -E "mResumedActivity|topResumedActivity" | grep -q RexPs1 && break; ver | grep -q "Jugar así" && tocar "Jugar así"; done; sleep 10; foto 14_jugando
    adb shell dumpsys activity activities | grep -E "mResumedActivity|topResumedActivity" | grep -q RexPs1 || { echo "::error::«Jugar» no abrió el juego"; ver | grep -oP 'text="\K[^"]+' | head -40; MAL=1; }
    # Modo liviano (la memoria se midió antes de «Jugar»): la página de REX se cierra sola, el juego sigue y al salir vuelve PlayStation.
    J1=$(adb shell pidof $P:ps1); true
    for k in $(seq 15); do [ -z "$(adb shell pidof $P)" ] && break; sleep 4; done; sleep 5; foto 14b_liviano
    [ -z "$(adb shell pidof $P)" ] || { echo "::error::REX no se apartó"; MAL=1; }
    [ -n "$J1" ] && [ "$J1" = "$(adb shell pidof $P:ps1)" ] || { echo "::error::El juego no siguió al apartarse REX"; MAL=1; }
    echo "::notice::Con REX apartado: $(peso) MB. Libre: $(adb shell cat /proc/meminfo | awk '/MemAvailable/{print int($2/1024)}') MB"
    adb logcat -d -s rex | grep "se aparta"; adb shell input keyevent BACK; sleep 3; tocar "Salir"
    for k in $(seq 10); do sleep 4; ver | grep -q "Agregar" && break; done; foto 14c_vuelve
    ver | grep -q "Conseguir juegos" || { echo "::error::Al salir no volvió a PlayStation"; ver | grep -oP 'text="\K[^"]+' | head -20; MAL=1; }
  else echo "::error::«Abrir con REX» no mostró la hoja (id $I)"; ver | grep -oP 'text="\K[^"]+' | head -20; adb logcat -d | grep -iE "tauri|chromium|RustStd|UriGrants|Permission Denial" | tail -20; MAL=1; fi
fi
# PS2: un disco de 8 GB y dos capas, y uno que no arranca (REX debe decir la causa al volver).
if [ $C = ps2 ]; then
  python3 -c "
import sys,struct; b=bytearray(open(sys.argv[1],'rb').read()); b[16*2048+80:16*2048+84]=struct.pack('<I',1950000); open('/tmp/capa1','wb').write(b)
open('/tmp/malo','wb').write(bytes(b).replace(b'BOOT2',b'XXXX2'))" "$2"
  adb push /tmp/capa1 $D/juego/grande.iso; adb push /tmp/malo $D/juego/malo.iso
  # La segunda capa: su volumen empieza 16 sectores antes de donde se busca el descriptor.
  adb shell "dd if=$D/juego/malo.iso of=$D/juego/grande.iso bs=2048 seek=1949984 conv=notrunc; truncate -s 7987200000 $D/juego/grande.iso; ls -l $D/juego; chown -R $U:$U $D; restorecon -R $D"
  abrir2() { adb logcat -c; adb shell am force-stop $P; [ -z "$2" ] || { adb shell am start -W -n $P/.MainActivity; sleep 8; }; adb shell "am start -W -n $P/$P.RexPs1 --es pedido '$(echo "${E//$J/$1}" | sed "s/\"id\":\"prueba\"/\"id\":\"$1\"/")'"; }
  abrir2 grande.iso; for k in 1 2 3 4 5 6 7 8; do adb logcat -d -s rex | grep -q "el juego arrancó" && break; sleep 2; done; sleep 4; foto 15_grande
  adb logcat -d -s rex | grep "el juego arrancó" || { echo "::error::El disco de 8 GB no abrió"; MAL=1; }
  adb logcat -d -v time | grep -E "Fatal signal" && MAL=1; adb logcat -d -v time -s rex | head -20
  abrir2 malo.iso si; for k in 1 2 3 4 5 6; do sleep 3; ver | grep -q "se cerró solo" && break; done; foto 16_causa
  if ver | grep -q "se cerró solo"; then tocar "Qué pasó por dentro"; ver | grep -oP 'text="\K[^"]+' | tail -12; foto 17_por_dentro; ver | grep -q "BOOT2" || { echo "::error::No dijo la causa"; MAL=1; }
  else echo "::error::REX no contó que el juego se cerró"; adb shell ls -l $D; adb logcat -d | grep -E "chromium|rex|Fatal" | tail -20; MAL=1; fi
  adb logcat -d -s rex DEBUG | tail -30; adb logcat -c; adb logcat -b crash -c
fi
adb logcat -d -s rex DEBUG AndroidRuntime:E libc:F rex-ps1 | tail -90; adb logcat -d -b crash | tail -60
adb logcat -d | grep -E "FATAL EXCEPTION|Fatal signal" && MAL=1
exit ${MAL:-0}
