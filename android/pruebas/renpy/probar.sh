#!/bin/bash
# Prueba de Ren'Py en el Android emulado. Espera los juegos en /tmp/j/renpy8-grande.zip y renpy7-grande.zip. Firmado: CAZU
P=com.cazu.rex.movil; mkdir -p /tmp/c; rm -f /tmp/resumen.md; M=0
adb install -r -t "$(ls android/rex-movil/src-tauri/gen/android/app/build/outputs/apk/*/debug/*.apk | head -1)" || exit 1
adb root; sleep 3; adb wait-for-device
adb shell settings put global hide_error_dialogs 1
adb shell settings put system screen_off_timeout 1800000; adb shell svc power stayon true
adb shell settings put secure immersive_mode_confirmations confirmed
adb shell dumpsys package com.google.android.webview | grep -m1 versionName
for v in ${@:-8 7}; do
  adb shell pm clear $P > /dev/null
  adb shell rm -f "/sdcard/Download/*.zip"
  adb push /tmp/j/renpy$v-grande.zip /sdcard/Download/ > /dev/null
  adb shell content call --uri content://media --method scan_volume --arg external_primary > /dev/null; sleep 5
  node android/pruebas/renpy/tocar.js renpy$v-grande.zip renpy$v || M=1
done
echo "| juego | 1.ª vez: s hasta el menú | 2.ª vez | app máx MB | webview máx MB | resultado |"
echo "|---|---|---|---|---|---|"; cat /tmp/resumen.md
exit $M
