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
# Si el lanzador del emulador se atasca, su aviso tapaba REX y se comía el toque.
adb shell settings put global hide_error_dialogs 1
adb logcat -c
adb shell am start -W -n $P/.MainActivity
# Si los servicios de Google del emulador se caen al arrancar, Android cierra también a REX: se abre otra vez, una sola.
esperar "Agregar juego" 6 || { adb shell pidof $P || adb shell am start -W -n $P/.MainActivity; esperar "Agregar juego" 10 || MAL=1; }; foto 1_rex
tocar "Agregar juego"; sleep 6; foto 2_elegir
# En Android 11 emulado los «Recientes» del selector no hacen caso al toque: se prueba también desde Descargas y con el teclado.
ELEGIDO=
for k in recientes descargas teclado; do
  case $k in
    descargas) xy=$(ver | grep -oP 'content-desc="Show roots"[^>]*bounds="\K[^"]+' | centro); adb shell input tap $xy; sleep 3; tocar "Downloads"; sleep 3; foto 2_$k; tocar "JuegoUnity";;
    teclado) for t in 1 2 3 4 5 6 7 8; do adb shell input keyevent DPAD_DOWN; done; foto 2_$k; adb shell input keyevent ENTER;;
    *) tocar "JuegoUnity";;
  esac
  esperar "Intentarlo igual" 4 && { ELEGIDO=$k; MAL=0; echo "Selector: $k"; break; }
done
[ -n "$ELEGIDO" ] || { adb logcat -d | grep -iE "documentsui|REX|cazu" | tail -60; exit 1; }
foto 3_aviso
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
