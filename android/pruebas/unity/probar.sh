#!/bin/bash
# De punta a punta, tocando los botones: REX agrega un Unity de prueba, pide sus permisos y GameNative lo abre. Firmado: CAZU
set -x
MAL=0; P=com.cazu.rex.movil; G=app.gamenative; mkdir -p /tmp/c
. android/pruebas/unity/comun.sh
adb install -g /tmp/j/rex.apk || exit 1
adb install -g /tmp/j/gn.apk || exit 1
adb root; sleep 3; adb wait-for-device; fingir_grafica
mkdir -p /tmp/juego/P/Prueba_Data; for a in Prueba.exe UnityCrashHandler64.exe UnityPlayer.dll Prueba_Data/globalgamemanagers; do head -c 3000 /dev/urandom > /tmp/juego/P/$a; done
(cd /tmp/juego && python3 -m zipfile -c /tmp/JuegoUnity.zip P)
adb push /tmp/JuegoUnity.zip /sdcard/Download/; adb shell content call --uri content://media --method scan_volume --arg external_primary; sleep 3
adb logcat -c
adb shell am start -W -n $P/.MainActivity
esperar "Agregar juego" 15 || MAL=1; foto 1_rex
tocar "Agregar juego"; sleep 6; foto 2_elegir
# El selector de Android 11 no hace caso a un toque sin duración: se prueba también con el dedo un momento puesto.
for k in "tap" "swipe" "fila"; do xy=$(donde "JuegoUnity"); case $k in tap) adb shell input tap $xy;; swipe) adb shell input swipe $xy $xy 120;; fila) adb shell input swipe 540 $((${xy#* } + 40)) 540 $((${xy#* } + 40)) 120;; esac; esperar "Intentarlo igual" 4 && { echo "Selector: $k"; break; }; done; foto 3_aviso
tocar "Intentarlo igual"; foto 4_permiso; tocar "Dar el permiso"; sleep 4; foto 5_ajuste_rex
# El interruptor del ajuste de Android.
interruptor() { local xy; xy=$(ver | grep -oP '(checkable="true"|text="Allow access)[^>]*bounds="\K[^"]+' | tail -1 | centro); [ -n "$xy" ] && adb shell input tap $xy; sleep 3; foto $1; adb shell input keyevent BACK; sleep 6; }
interruptor 5b_dado
adb shell appops get $P MANAGE_EXTERNAL_STORAGE | tee /tmp/op | grep -q allow || { echo "::error::REX no quedó con el permiso: $(cat /tmp/op)"; MAL=1; }
esperar "Dar permiso a GameNative" 10 || MAL=1; foto 6_falta
adb shell ls -laR /sdcard/GameNative | tee /tmp/ls1
grep -q "Prueba.exe" /tmp/ls1 && ! grep -q CrashHandler /tmp/ls1 && grep -q "\.gamenative" /tmp/ls1 || { echo "::error::REX no dejó bien el juego en GameNative/CustomGames"; MAL=1; }
tocar "Dar permiso a GameNative"; sleep 4; foto 7_ajuste_gn; interruptor 7b_dado
adb shell appops get $G MANAGE_EXTERNAL_STORAGE | tee /tmp/op | grep -q allow || { echo "::error::GameNative no quedó con el permiso: $(cat /tmp/op)"; MAL=1; }
esperar "Todo listo" 5 || MAL=1; foto 8_listo
tocar "▶ Jugar"; tocar "Abrir igual"
for i in 1 2 3 4 5; do sleep 10; foto 9_gn$i; textos; done
adb shell dumpsys activity activities | grep -E "ResumedActivity"
adb shell ls -la /sdcard/GameNative/CustomGames
abrio_gamenative || MAL=1
adb logcat -d -b crash | grep -v BuildId | tail -20
exit $MAL
