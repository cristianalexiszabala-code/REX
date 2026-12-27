// Juego libre de prueba para el motor de PS2: cubos en 3D, un tono y un archivo del disco que se lee y se suma. Mientras
// carga no toca la imagen, como los juegos de verdad. Lo que mide queda en `rex` (lo busca probar.sh). Firmado: CAZU
#include <audsrv.h>
#include <dma.h>
#include <dma_tags.h>
#include <draw.h>
#include <draw3d.h>
#include <gif_tags.h>
#include <graph.h>
#include <gs_privileged.h>
#include <gs_psm.h>
#include <iopcontrol.h>
#include <kernel.h>
#include <fcntl.h>
#include <libcdvd.h>
#include <loadfile.h>
#include <malloc.h>
#include <math.h>
#include <math3d.h>
#include <packet.h>
#include <sifrpc.h>
#include <string.h>
#include <unistd.h>
#include "mesh_data.c"

#define CUBOS 40
volatile struct { char marca[8]; unsigned cuadros, leidos, libre, fallos, sonido; } rex __attribute__((aligned(16), section(".data"))) = {"REXPS2!", 0, 0, 0, 0, 0};
static unsigned char lectura[64 * 2048] __attribute__((aligned(64)));
static short tono[1024] __attribute__((aligned(64)));

// Lee ZDATOS.BIN entero: cada palabra vale su posición, así que la suma se sabe de antemano.
static void leer(int sectores) {
    static unsigned van; static int f = -1;
    if (f < 0 && (f = open("cdrom0:\\ZDATOS.BIN;1", O_RDONLY)) < 0) { rex.fallos |= 1; return; }
    for (int i = 0; i < sectores; i += 64) {
        if (van >= 8192) { van = 0; lseek(f, 0, SEEK_SET); }
        if (read(f, lectura, sizeof lectura) != sizeof lectura) { rex.fallos |= 2; return; }
        unsigned *p = (unsigned *)lectura;
        for (int k = 0; k < 64 * 512; k++) if (p[k] != van * 512 + k) { rex.fallos |= 8; return; }
        van += 64; rex.leidos += 64;
    }
}

int main(void) {
    SifInitRpc(0);
    sceCdInit(SCECdINIT); sceCdDiskReady(0);
    SifLoadModule("cdrom0:\\LIBSD.IRX;1", 0, 0); SifLoadModule("cdrom0:\\AUDSRV.IRX;1", 0, 0);
    if (audsrv_init() == 0) {
        struct audsrv_fmt_t f = {48000, 16, 2};
        audsrv_set_format(&f); audsrv_set_volume(MAX_VOLUME);
        for (int i = 0; i < 512; i++) tono[i * 2] = tono[i * 2 + 1] = (short)(9000 * sinf(i * 6.2831853f * 4 / 512));
        rex.sonido = 1;
    } else rex.fallos |= 16;

    framebuffer_t c = {0}; zbuffer_t z = {0};
    dma_channel_initialize(DMA_CHANNEL_GIF, NULL, 0); dma_channel_fast_waits(DMA_CHANNEL_GIF);
    c.width = 640; c.height = 448; c.psm = GS_PSM_32; c.address = graph_vram_allocate(640, 448, GS_PSM_32, GRAPH_ALIGN_PAGE);
    z.enable = DRAW_ENABLE; z.method = ZTEST_METHOD_GREATER_EQUAL; z.zsm = GS_ZBUF_32; z.address = graph_vram_allocate(640, 448, GS_ZBUF_32, GRAPH_ALIGN_PAGE);
    graph_initialize(c.address, 640, 448, GS_PSM_32, 0, 0);
    packet_t *p = packet_init(60000, PACKET_NORMAL); qword_t *q = draw_setup_environment(p->data, 0, &c, &z);
    q = draw_finish(draw_primitive_xyoffset(q, 0, 2048 - 320, 2048 - 224));
    dma_channel_send_normal(DMA_CHANNEL_GIF, p->data, q - p->data, 0, 0); dma_wait_fast();

    leer(4096);  // 8 MB de una vez, sin pintar nada

    VECTOR *t = memalign(128, sizeof(VECTOR) * vertex_count); xyz_t *v = memalign(128, sizeof(xyz_t) * vertex_count); color_t *co = memalign(128, sizeof(color_t) * vertex_count);
    prim_t prim = {.type = PRIM_TRIANGLE, .shading = PRIM_SHADE_GOURAUD, .mapping = 0, .fogging = 0, .blending = 0, .antialiasing = 0, .mapping_type = PRIM_MAP_ST, .colorfix = PRIM_UNFIXED};
    color_t color = {.r = 0x80, .g = 0x80, .b = 0x80, .a = 0x80, .q = 1.0f};
    MATRIX mundo, camara, vista, todo; VECTOR ojo = {0, 0, 160, 1}, recto = {0, 0, 0, 1};
    create_view_screen(vista, graph_aspect_ratio(), -3, 3, -3, 3, 1, 2000);
    for (;; rex.cuadros++) {
        qword_t *cab = p->data; q = cab + 1;
        q = draw_enable_tests(draw_clear(draw_disable_tests(q, 0, &z), 0, 2048 - 320, 2048 - 224, 640, 448, 0x10, 0x20, 0x40), 0, &z);
        for (int n = 0; n < CUBOS; n++) {
            VECTOR donde = {(n % 8 - 3.5f) * 26, (n / 8 - 2) * 26, 0, 1}, giro = {rex.cuadros * 0.01f + n, rex.cuadros * 0.015f, 0, 1};
            create_local_world(mundo, donde, giro); create_world_view(camara, ojo, recto); create_local_screen(todo, mundo, camara, vista);
            calculate_vertices(t, vertex_count, vertices, todo);
            draw_convert_xyz(v, 2048, 2048, 32, vertex_count, (vertex_f_t *)t);
            draw_convert_rgbq(co, vertex_count, (vertex_f_t *)t, (color_f_t *)colours, 0x80);
            q = draw_prim_start(q, 0, &prim, &color);
            for (int i = 0; i < points_count; i++, q++) { q->dw[0] = co[points[i]].rgbaq; q->dw[1] = v[points[i]].xyz; }
            q = draw_prim_end(q, 2, DRAW_RGBAQ_REGLIST);
        }
        q = draw_finish(q);
        DMATAG_END(cab, (q - cab) - 1, 0, 0, 0);
        dma_wait_fast(); dma_channel_send_chain(DMA_CHANNEL_GIF, cab, q - cab, 0, 0);
        draw_wait_finish();
        while (rex.sonido && audsrv_available() >= (int)sizeof tono) audsrv_play_audio((char *)tono, sizeof tono);
        if (rex.cuadros % 60 == 59) leer(64);
        // Vueltas que alcanza a dar mientras espera: lo que le sobra al procesador.
        for (*GS_REG_CSR = 8; !(*GS_REG_CSR & 8);) rex.libre++;
    }
}
