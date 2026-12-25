# Lo que comparten las pruebas de Unity. Firmado: CAZU
foto() { adb exec-out screencap -p > /tmp/c/$1.png; }
ver() { adb shell rm -f /sdcard/u.xml; adb shell uiautomator dump /sdcard/u.xml > /dev/null 2>&1; adb shell cat /sdcard/u.xml; }
textos() { ver | grep -oP '(text|content-desc)="\K[^"]+' | sort -u | head -40; }
centro() { tr -c '0-9\n' ' ' | awk '{print int(($1+$3)/2), int(($2+$4)/2)}'; }
web() { python3 android/pruebas/unity/web.py "$@"; }
donde() { local r; r=$(web "$1"); [ -n "$r" ] && { echo "$r"; return; }; ver | grep -oP "text=\"[^\"]*$1[^\"]*\"[^>]*bounds=\"\K[^\"]+" | head -1 | centro; }
tocar() { local xy k; for k in 1 2 3 4; do xy=$(donde "$1"); [ -n "$xy" ] && break; sleep 3; done
  [ -n "$xy" ] || { echo "::error::No encuentro «$1»"; web; textos; MAL=1; return 1; }; sleep 1; adb shell input tap $xy; sleep 3; }
esperar() { local k; for k in $(seq 1 ${2:-5}); do [ -n "$(donde "$1")" ] && return 0; sleep 4; done; echo "::error::No salió «$1»"; web; textos; return 1; }
# El emulador no tiene gráfica de verdad y GameNative se cierra al preguntarle el nombre: se le deja escrito el de un Snapdragon 680.
fingir_grafica() {
  local D=/data/data/$G/files U; U=$(adb shell stat -c %u /data/data/$G | tr -d '\r')
  python3 - <<'P'
c = lambda n, b: bytes([n << 3 | 2, len(b)]) + b
v = {"gpu_renderer2": "Adreno (TM) 610", "gpu_vendor": "Qualcomm", "gpu_version": "OpenGL ES 3.2"}
open("/tmp/w.pb", "wb").write(b"".join(c(1, c(1, k.encode()) + c(2, c(5, x.encode()))) for k, x in v.items()))
P
  adb shell mkdir -p $D/datastore; adb push /tmp/w.pb $D/datastore/WinlatorPreferences.preferences_pb; adb shell "chown -R $U:$U $D; restorecon -R $D"
}
# GameNative reconoció el juego y lo empezó a preparar.
abrio_gamenative() {
  if ver | grep -qiE "not installed|no instalado|no está instalado"; then echo "::error::GameNative no reconoció el juego"; return 1; fi
  adb shell "find /data/data/$G -maxdepth 6 -name '*CUSTOM_GAME*' -o -maxdepth 6 -name Prueba" | tee /tmp/hechos
  # En Android 11 emulado GameNative se cierra antes (le pregunta a la gráfica, que ahí no existe): solo se mira que REX se lo pidió bien.
  if [ ! -s /tmp/hechos ] && [ "$(adb shell getprop ro.build.version.sdk | tr -d '\r')" -le 30 ]; then
    adb logcat -d | grep "START u0" | grep -q "app.gamenative.LAUNCH_GAME" && { echo "Solo comprobado: REX le mandó el juego a GameNative"; return 0; }
  fi
  [ -s /tmp/hechos ] || { echo "::error::GameNative no empezó a preparar el juego"; return 1; }
}
