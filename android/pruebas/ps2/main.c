// Programa libre de prueba para PS2: una «vida» que baja sola y la ficha de un «jugador». Firmado: CAZU
#include <debug.h>
#include <graph.h>
#include <kernel.h>
#include <sifrpc.h>
volatile int vida = 500;
volatile unsigned char jugador[4] = {78, 82, 65, 90};
int main(void) {
    sceSifInitRpc(0);
    init_scr();
    scr_setbgcolor(0x604020);
    scr_clear();
    for (int n = 0;; n++) {
        if (n % 30 == 0) vida--;
        scr_setXY(2, 4);
        scr_printf("Vida: %6d   Jugador: %d %d %d %d ", vida, jugador[0], jugador[1], jugador[2], jugador[3]);
        graph_wait_vsync();
    }
}
