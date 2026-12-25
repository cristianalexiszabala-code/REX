# Instala PPSSPP con el depurador encendido y abre el programa de prueba. Lo usan probar.sh y burbuja.sh. Firmado: CAZU
P=org.ppsspp.ppsspp; mkdir -p /tmp/c
adb root; sleep 3; adb wait-for-device
adb install -r -g /tmp/j/ppsspp.apk || exit 1
# El Vulkan del Android emulado se cae: OpenGL. Una primera vez para que cree sus carpetas.
adb shell monkey -p $P 1 > /dev/null; sleep 6; adb exec-out screencap -p > /tmp/c/0_primera.png; adb shell am force-stop $P
U=$(adb shell stat -c %u /data/data/$P | tr -d '\r'); E=/storage/emulated/0/Android/data/$P/files
adb shell "mkdir -p $E/PSP/SYSTEM /data/data/$P/files; echo -n $E > /data/data/$P/files/memstick_dir.txt; chown -R $U:$U /data/data/$P/files; restorecon -R /data/data/$P/files"
printf '[General]\nRemoteDebuggerOnStartup = True\nRemoteISOPort = 28013\nFirstRun = False\n[Graphics]\nGraphicsBackend = 0 (OPENGL)\n' > /tmp/ppsspp.ini
adb push /tmp/ppsspp.ini $E/PSP/SYSTEM/ppsspp.ini; adb push android/pruebas/psp/EBOOT.PBP $E/EBOOT.PBP
adb shell "chown -R $U /data/media/0/Android/data/$P"
# Lo puesto por adb lleva otra etiqueta y la app no puede leerlo.
adb shell "chcon -R $(adb shell ls -dZ /data/media/0/Download | cut -d" " -f1) /data/media/0/Android/data/$P; ls -lZ $E /data/media/0/Android/data/$P/files"
adb logcat -c
adb shell am start -W -a android.intent.action.VIEW -d "file://$E/EBOOT.PBP" -t application/octet-stream -n $P/.PpssppActivity
sleep 15; adb exec-out screencap -p > /tmp/c/1_juego.png
