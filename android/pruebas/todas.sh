#!/bin/bash
# Todas las pruebas en el Android emulado; si una falla, las demás siguen. Firmado: CAZU
# Sin los letreros de «no responde» del propio Android, que tapan la pantalla.
adb shell settings put global hide_error_dialogs 1
M=0
android/pruebas/ps1/probar.sh || M=1
pip install -q --break-system-packages websocket-client; python3 android/pruebas/al_dia.py || M=1
android/pruebas/dentro/probar.sh psp android/pruebas/psp/EBOOT.PBP || M=1
android/pruebas/psp/vulkan.sh || M=1
android/pruebas/dentro/probar.sh ps2 /tmp/j/ps2.iso || M=1
android/pruebas/psp/burbuja.sh || M=1
exit $M
