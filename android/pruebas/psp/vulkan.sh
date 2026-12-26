#!/bin/bash
# vulkan.sh: PSP por Vulkan dentro de REX, con el «PSP de REX» si está en /tmp/j/rexpsp.so (si no, con el de libretro).
# Va después de dentro/probar.sh psp, que deja las letras y los ajustes por juego en su sitio. Firmado: CAZU
set -x
P=com.cazu.rex.movil; D=/data/data/$P/psp; M=0; mkdir -p /tmp/c
N=/tmp/j/rexpsp.so; [ -f $N ] || { echo "::warning::Sin el PSP de REX compilado: se prueba con el de libretro"; N=/tmp/j/psp.so; }
adb root; sleep 3; adb wait-for-device; adb shell am force-stop $P
U=$(adb shell stat -c %u /data/data/$P | tr -d '\r')
adb shell mkdir -p $D/juego; adb push $N $D/rexpsp_libretro_android.so; adb push android/psp/banco/banco.pbp $D/juego/banco.pbp
adb shell "chown -R $U:$U $D; restorecon -R $D"
abrir() { # abrir <foto> <ajustes>
  adb shell am force-stop $P; adb logcat -c
  adb shell "rm -f $D/rapidas*/vk*/0.*" # sin partida de antes no pregunta «¿Seguir?»
  local E="{\"consola\":\"psp\"$MOTOR,\"nucleo\":\"$D/rexpsp_libretro_android.so\",\"datos\":\"$D\",\"id\":\"vk\",\"titulo\":\"Banco\",\"serie\":\"\",\"principal\":\"banco.pbp\",\"calidad\":\"ahorro\",\"ajustes\":$2,\"archivos\":[{\"nombre\":\"banco.pbp\",\"uri\":\"file://$D/juego/banco.pbp\"}]}"
  adb shell "am start -W -n $P/$P.RexPs1 --es pedido '$E'"; sleep 25; adb exec-out screencap -p > /tmp/c/vk_$1.png
}
revisar() { # revisar <qué> <texto que tiene que salir>
  adb logcat -d -s rex | grep -E "gráfica|ventana|Vulkan|no pude|intermedias|va lento" | head -12
  adb logcat -d -s rex | grep -q "$2" || { echo "::error::$1: no salió «$2»"; M=1; }
  adb logcat -d -s rex | grep "no pude mostrar" && { echo "::error::$1: no pudo mostrar"; M=1; }
  adb logcat -d | grep -E "FATAL EXCEPTION|Fatal signal" && { echo "::error::$1: se cerró"; adb logcat -d -b crash | tail -40; M=1; }
  adb shell pidof $P:ps1 || { echo "::error::$1: el juego no sigue abierto"; M=1; }
}
abrir 1_opengl '{"rex_grafica":"opengl"}'; revisar OpenGL "gráfica: "
if adb shell getprop ro.hardware.vulkan | grep -q .; then
  abrir 2_vulkan '{"rex_grafica":"vulkan"}'; revisar Vulkan "ventana Vulkan"
  # Una llamada: la ventana desaparece y vuelve.
  adb shell input keyevent HOME; sleep 4; adb shell "am start -W -n $P/$P.RexPs1 --activity-reorder-to-front"; sleep 4
  adb shell input tap 1000 500; sleep 5; adb exec-out screencap -p > /tmp/c/vk_3_vuelve.png; revisar "Volver al juego" "ventana Vulkan"
  [ $(adb logcat -d -s rex | grep -c "ventana Vulkan") -ge 2 ] || { echo "::error::No rehízo la ventana al volver"; M=1; }
  abrir 4_medias '{"rex_grafica":"vulkan","rex_medias":"enabled","rex_nitidez":"100","rex_vivos":"enabled"}'; revisar "Imágenes intermedias" "ventana Vulkan"
  # La primera vez REX prueba solo las calidades y, al volver a abrir, Vulkan contra OpenGL.
  espero() { for i in $(seq 24); do adb shell cat /data/data/$P/shared_prefs/ps1.xml | grep -E "$1" && return; sleep 10; done; echo "::error::La prueba automática no terminó: $1"; adb logcat -d -s rex rex-ps1 | tail -20; M=1; }
  MOTOR=',"motor":"rex"'; adb shell rm -f /data/data/$P/shared_prefs/ps1.xml
  abrir 5_sola '{}'; espero 'probado_psp_rex_vk'; adb exec-out screencap -p > /tmp/c/vk_5_sola.png
  adb shell input keyevent HOME; sleep 5
  abrir 6_grafica '{}'; espero 'vk_(ya|no)_psp_rex_vk'; adb exec-out screencap -p > /tmp/c/vk_6_grafica.png
  adb logcat -d | grep -E "FATAL EXCEPTION|Fatal signal" && { echo "::error::Prueba automática: se cerró"; M=1; }
else echo "::warning::Este Android emulado no tiene Vulkan"; fi
# Las tres fotos con el juego deben tener la escena (muchos colores), no una pantalla lisa.
python3 - <<'P' || M=1
import subprocess, glob, sys
mal = 0
for f in sorted(glob.glob("/tmp/c/vk_*.png")):
    b = subprocess.run(["convert", f, "-resize", "160x90!", "-depth", "4", "rgb:-"], capture_output=True).stdout
    n = len({b[i:i + 3] for i in range(0, len(b), 3)}); print(f, n, "colores")
    if n < 25: print(f"::error::{f} salió vacía"); mal = 1
sys.exit(mal)
P
exit $M
