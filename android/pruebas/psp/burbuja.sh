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
ver | tee /tmp/c/menu.txt
adb logcat -d | grep -E "FATAL|AndroidRuntime|RexCapa" | tail -30
grep -q 'sigue corriendo' /tmp/c/menu.txt || { echo "::error::La burbuja no entró al juego"; exit 1; }
