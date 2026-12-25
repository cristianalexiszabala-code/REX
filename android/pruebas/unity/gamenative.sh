#!/bin/bash
# ¿GameNative abre por su número un juego que otra app dejó en GameNative/CustomGames? Firmado: CAZU
set -x
G=app.gamenative; R=/sdcard/GameNative/CustomGames/Prueba; mkdir -p /tmp/c
foto() { adb exec-out screencap -p > /tmp/c/$1.png; }
textos() { adb shell uiautomator dump /sdcard/u.xml > /dev/null; adb shell cat /sdcard/u.xml | grep -oP '(text|content-desc)="\K[^"]+' | sort -u | head -40; }
adb install -g /tmp/j/gn.apk || exit 1
adb shell appops set $G MANAGE_EXTERNAL_STORAGE allow
mkdir -p /tmp/juego/Prueba_Data; for a in Prueba.exe UnityPlayer.dll Prueba_Data/globalgamemanagers; do echo MZ > /tmp/juego/$a; done
echo '{"appId":123456789}' > /tmp/juego/.gamenative
adb shell mkdir -p $R; adb push /tmp/juego/. $R/; adb shell ls -laR $R
adb logcat -c
adb shell am start -W -a $G.LAUNCH_GAME -p $G --ei app_id 123456789 --es game_source CUSTOM_GAME --es exec_args "'-force-d3d11 -force-gfx-direct'"
for i in 1 2 3 4 5 6; do sleep 12; foto a$i; textos; done
adb shell ls -la $R /sdcard/GameNative
adb logcat -d | grep -iE "IntentLaunch|CustomGame|GameNative|Pluvia|preLaunch|FATAL|AndroidRuntime" | grep -v "D/Zygote" | cut -c1-260 | head -120
adb logcat -d -b crash | tail -30
