// Programa libre de prueba para PSP: una «vida» que baja sola y la ficha de un «jugador». Firmado: CAZU
#include <pspdebug.h>
#include <pspdisplay.h>
#include <pspkernel.h>
PSP_MODULE_INFO("REX prueba", 0, 1, 0);
PSP_MAIN_THREAD_ATTR(THREAD_ATTR_USER);
volatile int vida = 500;
volatile unsigned char jugador[4] = {78, 82, 65, 90};
int main(void) {
    pspDebugScreenInit();
    pspDebugScreenSetBackColor(0xFF604020);
    pspDebugScreenClear();
    for (int n = 0;; n++) {
        if (n % 30 == 0) vida--;
        pspDebugScreenSetXY(0, 2);
        pspDebugScreenPrintf("Vida: %6d   Jugador: %d %d %d %d ", vida, jugador[0], jugador[1], jugador[2], jugador[3]);
        sceDisplayWaitVblankStart();
    }
}
