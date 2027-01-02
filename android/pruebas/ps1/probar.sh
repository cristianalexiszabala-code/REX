#!/bin/bash
# Prueba de la pantalla de PS1 en un Android emulado: abre un disco, toca, guarda y abre el menú. Deja capturas en /tmp/c.
# Firmado: CAZU
set -x
P=com.cazu.rex.movil; D=/data/data/$P/ps1; mkdir -p /tmp/c
adb root; sleep 3; adb wait-for-device
adb install -r -t "$(ls android/rex-movil/src-tauri/gen/android/app/build/outputs/apk/*/debug/*.apk | head -1)" || exit 1
adb shell monkey -p $P 1; sleep 8; adb shell am force-stop $P
U=$(adb shell stat -c %u /data/data/$P | tr -d '\r')
adb shell mkdir -p $D/juego
adb push /tmp/j/nucleo.so $D/pcsx_rearmed_libretro_android.so; adb push /tmp/j/disco.cue /tmp/j/disco.bin $D/juego/
adb shell "chown -R $U:$U $D; restorecon -R $D"
cat > /tmp/pedido.json <<J
{"nucleo":"$D/pcsx_rearmed_libretro_android.so","datos":"$D","id":"prueba","titulo":"Disco de prueba","principal":"disco.cue","calidad":"ahorro","ajustes":{},"archivos":[{"nombre":"disco.cue","uri":"file://$D/juego/disco.cue"},{"nombre":"disco.bin","uri":"file://$D/juego/disco.bin"}]}
J
abrir() { adb shell "am start -W -n $P/com.cazu.rex.movil.RexPs1 --es pedido '$(tr -d '\n' < /tmp/pedido.json)'"; }
foto() { adb exec-out screencap -p > /tmp/c/$1.png; }
adb logcat -c
abrir; sleep 12; foto 1_juego
T=$(adb shell wm size | grep -oE '[0-9]+x[0-9]+' | tail -1); A=${T%x*}; L=${T#*x}; [ "$A" -gt "$L" ] && { x=$A; A=$L; L=$x; }
adb shell input tap $((L/2 - A*75/1000)) $((A*7/100)); sleep 3; foto 2_menu
# Los botones del lado: cada uno a su altura (se busca por el texto, no por la posición).
buscar() { adb shell uiautomator dump /sdcard/u.xml >/dev/null; python3 - "$1" <<'Y' > /tmp/xy
import re,subprocess,sys
t=subprocess.run(['adb','shell','cat','/sdcard/u.xml'],capture_output=True,text=True).stdout
for n in re.findall(r'<node [^>]*>',t):
    m=re.search(r'text="([^"]*)"',n)
    if m and sys.argv[1] in m[1]:
        a,b,c,d=map(int,re.search(r'bounds="\[(\d+),(\d+)\]\[(\d+),(\d+)\]"',n).groups()); print((a+c)//2,(b+d)//2); break
Y
}
atras() { adb shell input keyevent BACK; sleep 2; }
tocar() { buscar "$1"
  # Puede estar más abajo: se corre la hoja (con el dedo dentro del menú).
  for k in 1 2 3 4 5 6 7 8; do [ -s /tmp/xy ] && break; adb shell input swipe $((L*2/10)) $((A*8/10)) $((L*2/10)) $((A*3/10)) 400; sleep 1; buscar "$1"; done
  [ -s /tmp/xy ] || { echo "::error::No encuentro «$1»"; MAL=1; return; }; adb shell input tap $(cat /tmp/xy); sleep 2; }
tocar "Guardar y cargar"; foto 2b_partida; atras; tocar Trucos; foto 3_trucos
tocar "Dinero"; foto 4_buscar
tocar "No veo"; foto 5_resultados
atras; tocar "Imagen y velocidad"; foto 6_ajustes; tocar "Nitidez"; foto 6b_opcion; atras; atras
tocar "Mi celular"; foto 6c_celular; atras; tocar "Controles"; foto 7_controles
tocar "Mover los botones"; adb shell input swipe $((L*9/100)) $((A*10/100)) $((L*30/100)) $((A*45/100)) 600; sleep 1; foto 7b_mover; tocar "Listo"; atras
tocar "Salir"; sleep 5
adb shell ls -lR $D/rapidas $D/partidas | tee /tmp/c/guardado.txt
grep -q 0.estado /tmp/c/guardado.txt || { echo "::error::No guardó al salir"; MAL=1; }
abrir; sleep 6; foto 8_seguir
adb logcat -d | grep -E "FATAL|AndroidRuntime|DEBUG  |rex-ps1|$P" | tail -60
adb logcat -d | grep -E "FATAL EXCEPTION|Fatal signal" && MAL=1
exit ${MAL:-0}
