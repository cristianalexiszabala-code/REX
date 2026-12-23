#!/bin/bash
# Arma el juego de mentira, lo abre en el Android de prueba y usa las teclas de REX. Firmado: CAZU
set -ex
cd "$(dirname "$0")"
BT=$(ls -d "$ANDROID_HOME"/build-tools/* | sort -V | tail -1); AJ=$(ls "$ANDROID_HOME"/platforms/android-3*/android.jar | sort -V | tail -1)
mkdir -p /tmp/j/c && javac --release 11 -cp "$AJ" -d /tmp/j/c juego/src/com/cazu/prueba/Juego.java
"$BT/d8" --min-api 24 --lib "$AJ" --output /tmp/j $(find /tmp/j/c -name '*.class')
"$BT/aapt2" link -o /tmp/j/s.apk -I "$AJ" --manifest juego/AndroidManifest.xml
(cd /tmp/j && zip -q s.apk classes.dex && "$BT/zipalign" -f 4 s.apk a.apk)
keytool -genkeypair -keystore /tmp/j/k -storepass prueba1234 -alias a -keyalg RSA -validity 30 -dname CN=prueba
"$BT/apksigner" sign --ks /tmp/j/k --ks-pass pass:prueba1234 /tmp/j/a.apk
V=$(curl -sfL -H "Authorization: Bearer $GH_TOKEN" https://api.github.com/repos/Genymobile/scrcpy/releases/latest | python3 -c 'import json,sys;print(json.load(sys.stdin)["tag_name"][1:])')
curl -sfLo /tmp/j/servidor "https://github.com/Genymobile/scrcpy/releases/download/v$V/scrcpy-server-v$V"
adb install -r /tmp/j/a.apk; adb shell getprop ro.product.cpu.abilist
adb shell settings put global policy_control immersive.full='*'
adb shell monkey -p com.cazu.prueba -c android.intent.category.LAUNCHER 1; sleep 12
adb exec-out screencap -p > /tmp/j/pantalla.png; adb logcat -c
cargo run -q -- adb "$(adb devices | awk 'NR==2{print $1}')" /tmp/j/servidor "$V"
adb logcat -d -s REXJUEGO:I | tee /tmp/j/dedos.txt
grep -q 'ACTION_POINTER_DOWN' /tmp/j/dedos.txt; tail -1 /tmp/j/dedos.txt | grep -q ACTION_UP
# Lo que usa apk_teclas.rs para seguir al juego
adb shell "dumpsys window displays | grep -m1 -o 'cur=[0-9]*x[0-9]*'; dumpsys window | grep -m1 mCurrentFocus; dumpsys input_method | grep -c mInputShown=true" || true
