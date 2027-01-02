/* REX: la luz con rayos del motor de PS1 (rex_luz.cpp). Firmado: CAZU */
#pragma once
#include <stdint.h>
#ifdef __cplusplus
extern "C" {
#endif
extern int rexOn; /* ¿Hay algo de luz encendido? Si no, nada de esto trabaja. */
struct rex_punto { int32_t ir1, ir2; uint32_t v01, v2; uint16_t sz; };
/* La PS1 no guarda profundidad. Se apunta la de cada punto cuando el juego lo calcula... */
void rexGte(const struct rex_punto *p, int32_t sxy, int32_t ofx, int32_t ofy, uint16_t h);
/* ...y se busca cuando manda a dibujar un triángulo que usa ese mismo punto. */
void rexDibujos(const uint32_t *lista, int cuantas, const uint32_t *regs);
/* Lo que sale en la pantalla: de dónde de la memoria de video, y en qué parte de la imagen. */
void rexPantalla(const uint16_t *vram, int de_x, int de_y, int x, int y, int w, int h, int ancho, int alto);
void rexNiveles(int rayos, int reflejos, int detalle);
#ifdef __cplusplus
}
#endif
