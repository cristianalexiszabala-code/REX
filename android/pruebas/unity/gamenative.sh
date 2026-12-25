#!/bin/bash
# ¿GameNative abre por su número un juego que otra app dejó en GameNative/CustomGames? Firmado: CAZU
set -x
G=app.gamenative; R=/sdcard/GameNative/CustomGames/Prueba; mkdir -p /tmp/c
foto() { adb exec-out screencap -p > /tmp/c/$1.png; }
textos() { adb shell uiautomator dump /sdcard/u.xml > /dev/null; adb shell cat /sdcard/u.xml | grep -oP '(text|content-desc)="\K[^"]+' | sort -u | head -40; }
adb install -g /tmp/j/gn.apk || exit 1
adb shell appops set $G MANAGE_EXTERNAL_STORAGE allow
# El emulador no tiene gráfica de verdad y GameNative se cierra al preguntarle el nombre: se le deja escrito el de un Snapdragon 680.
adb root; sleep 3; adb wait-for-device
D=/data/data/$G/files; U=$(adb shell stat -c %u /data/data/$G | tr -d '\r')
python3 - <<'P'
c = lambda n, b: bytes([n << 3 | 2, len(b)]) + b
v = {"gpu_renderer2": "Adreno (TM) 610", "gpu_vendor": "Qualcomm", "gpu_version": "OpenGL ES 3.2"}
open("/tmp/w.pb", "wb").write(b"".join(c(1, c(1, k.encode()) + c(2, c(5, x.encode()))) for k, x in v.items()))
P
adb shell mkdir -p $D/datastore; adb push /tmp/w.pb $D/datastore/WinlatorPreferences.preferences_pb; adb shell "chown -R $U:$U $D; restorecon -R $D"
mkdir -p /tmp/juego/Prueba_Data; for a in Prueba.exe UnityPlayer.dll Prueba_Data/globalgamemanagers; do echo MZ > /tmp/juego/$a; done
echo '{"appId":123456789}' > /tmp/juego/.gamenative
adb shell mkdir -p $R; adb push /tmp/juego/. $R/; adb shell ls -laR $R
adb logcat -c
adb shell am start -W -a $G.LAUNCH_GAME -p $G --ei app_id 123456789 --es game_source CUSTOM_GAME --es exec_args "'-force-d3d11 -force-gfx-direct'"
for i in 1 2 3 4 5 6; do sleep 12; foto a$i; textos; done
adb shell ls -la $R /sdcard/GameNative
adb logcat -d | grep -iE "IntentLaunch|CustomGame|GameNative|Pluvia|preLaunch|FATAL|AndroidRuntime" | grep -vE 'BroadcastQueue|dex2oat|PackageManager' | cut -c1-260 | head -120
adb logcat -d -b crash | tail -30
