#!/bin/bash
# La burbuja de trucos de REX encima de un PPSSPP de verdad (REX ya está instalado). Firmado: CAZU
set -x
. android/pruebas/psp/abrir.sh
R=com.cazu.rex.movil
adb shell appops set $R SYSTEM_ALERT_WINDOW allow
adb shell "am start-foreground-service -n $R/.RexCapaTrucos -a com.cazu.rex.TRUCOS_ABRIR --es pedido '{\"consola\":\"psp\",\"ajustes\":{}}'"
sleep 4; foto() { adb exec-out screencap -p > /tmp/c/b$1.png; }; foto 1_burbuja
ver() { adb shell uiautomator dump /sdcard/u.xml > /dev/null; adb shell cat /sdcard/u.xml | grep -o 'text="[^"]\+"'; }
D=$(adb shell wm density | grep -oE '[0-9]+' | tail -1)
adb shell input tap $((31*D/160)) $((93*D/160)); sleep 6; foto 2_menu
for i in 1 2 3 4 5 6; do ver > /tmp/c/menu.txt; grep -q 'Listos para encender' /tmp/c/menu.txt && break; sleep 3; done
cat /tmp/c/menu.txt
adb logcat -d | grep -E "FATAL|AndroidRuntime|RexCapa" | tail -30
grep -q 'Listos para encender' /tmp/c/menu.txt || { adb shell 'cat /proc/net/tcp /proc/net/tcp6' | grep ' 0A '; echo "::error::La burbuja no entró al juego"; exit 1; }
foto 2_menu
# Toca un botón por su texto.
tocar() {
  adb shell uiautomator dump /sdcard/u.xml > /dev/null
  adb shell input tap $(adb shell cat /sdcard/u.xml | grep -oP "text=\"[^\"]*$1[^\"]*\"[^>]*bounds=\"\K[^\"]+" | head -1 | tr -c '0-9\n' ' ' | awk '{print int(($1+$3)/2), int(($2+$4)/2)}')
}
adb shell input keyevent BACK; sleep 2; foto 2b_inicio; tocar 'Mi celular'; sleep 3; foto 3_celular; ver | tee /tmp/c/celular.txt
tocar 'Ver FPS'; sleep 2; adb shell input keyevent BACK; sleep 2; tocar Seguir; sleep 4; foto 4_contador
adb shell input tap $((31*D/160)) $((93*D/160)); sleep 3; tocar 'Trucos'; sleep 4; tocar 'Ver todos'; sleep 12; foto 5_listas; ver | head -20
grep -q 'Temperatura' /tmp/c/celular.txt || { echo "::error::No salió «Mi celular»"; exit 1; }
