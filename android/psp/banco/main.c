// Banco de velocidad para PSP: una escena como las de un juego (muchos objetos, texturas que cambian, un
// personaje con huesos, un efecto a pantalla completa y cuentas del procesador). Firmado: CAZU
#include <math.h>
#include <pspdisplay.h>
#include <pspge.h>
#include <pspgu.h>
#include <pspgum.h>
#include <pspkernel.h>
#include <string.h>
PSP_MODULE_INFO("REX banco", 0, 1, 0);
PSP_MAIN_THREAD_ATTR(THREAD_ATTR_USER | THREAD_ATTR_VFPU);
#define OBJETOS 350
#define TEXTURAS 24
static unsigned int __attribute__((aligned(16))) lista[262144];
typedef struct { float u, v; unsigned color; float nx, ny, nz, x, y, z; } V;
typedef struct { float w[4]; float u, v; float nx, ny, nz, x, y, z; } H;
static V __attribute__((aligned(16))) bola[12 * 13];
static unsigned short __attribute__((aligned(16))) ibola[12 * 12 * 6];
static H __attribute__((aligned(16))) tubo[32 * 33];
static unsigned short __attribute__((aligned(16))) itubo[32 * 32 * 6];
static unsigned char __attribute__((aligned(16))) tex[TEXTURAS][64 * 64];
static unsigned __attribute__((aligned(16))) paleta[TEXTURAS][256];
static unsigned mundo[65536];
volatile unsigned cuadros, cuenta;

static unsigned pensar(unsigned s) {  // lógica: mapa, ramas y saltos
    for (int i = 0; i < 24000; i++) {
        s = s * 1664525u + 1013904223u;
        unsigned *p = &mundo[s >> 16];
        if (*p & 1) *p = (*p >> 1) + (s & 255); else if (s & 64) *p += s ^ (*p << 3); else *p ^= 0x9E3779B9u;
    }
    return s;
}
static void indices(unsigned short *d, int a, int b) {
    for (int j = 0; j < b; j++) for (int i = 0; i < a; i++) {
        int p = j * (a + 1 - 1 + 0) + i, q = j * a + (i + 1) % a;
        *d++ = p; *d++ = q; *d++ = p + a; *d++ = q; *d++ = q + a; *d++ = p + a;
    }
}
int main(void) {
    for (int j = 0; j <= 12; j++) for (int i = 0; i < 12; i++) {
        float a = j * GU_PI / 12, b = i * 2 * GU_PI / 12;
        V *v = &bola[j * 12 + i];
        v->nx = v->x = sinf(a) * cosf(b); v->ny = v->y = cosf(a); v->nz = v->z = sinf(a) * sinf(b);
        v->u = i / 6.f; v->v = j / 6.f; v->color = 0xff808080 + i * 0x0a0502;
    }
    for (int j = 0; j <= 32; j++) for (int i = 0; i < 32; i++) {
        H *v = &tubo[j * 32 + i];
        float b = i * 2 * GU_PI / 32, t = j * 3 / 32.f; int k = t > 2.99f ? 2 : (int)t;
        memset(v->w, 0, 16); v->w[k] = 1 - (t - k); v->w[k + 1] = t - k;
        v->nx = cosf(b); v->ny = 0; v->nz = sinf(b); v->x = v->nx * .5f; v->z = v->nz * .5f; v->y = j / 8.f - 2; v->u = i / 8.f; v->v = j / 8.f;
    }
    indices(ibola, 12, 12); indices(itubo, 32, 32);
    for (int t = 0; t < TEXTURAS; t++) {
        for (int i = 0; i < 4096; i++) tex[t][i] = (i * (t + 3)) ^ (i >> 6);
        for (int i = 0; i < 256; i++) paleta[t][i] = 0xff000000 | (i * (0x010203 + t * 0x20104));
    }
    sceKernelDcacheWritebackAll();
    sceGuInit(); sceGuStart(GU_DIRECT, lista);
    sceGuDrawBuffer(GU_PSM_8888, (void *)0, 512); sceGuDispBuffer(480, 272, (void *)0x88000, 512); sceGuDepthBuffer((void *)0x110000, 512);
    sceGuOffset(2048 - 240, 2048 - 136); sceGuViewport(2048, 2048, 480, 272); sceGuDepthRange(65535, 0); sceGuScissor(0, 0, 480, 272);
    sceGuEnable(GU_SCISSOR_TEST); sceGuDepthFunc(GU_GEQUAL); sceGuEnable(GU_DEPTH_TEST); sceGuFrontFace(GU_CW); sceGuShadeModel(GU_SMOOTH);
    sceGuEnable(GU_TEXTURE_2D); sceGuEnable(GU_LIGHTING); sceGuEnable(GU_LIGHT0);
    sceGuFinish(); sceGuSync(0, 0); sceDisplayWaitVblankStart(); sceGuDisplay(GU_TRUE);
    void *atras = (void *)0;
    unsigned s = 1;
    for (int n = 0;; n++) {
        s = pensar(s); cuenta = s;
        // una textura y dos paletas cambian en cada cuadro
        int c = n % TEXTURAS;
        for (int i = 0; i < 4096; i += 7) tex[c][i] += n;
        paleta[c][n & 255] ^= 0x3f3f3f; sceKernelDcacheWritebackRange(tex[c], 4096); sceKernelDcacheWritebackRange(paleta, sizeof paleta);
        sceGuStart(GU_DIRECT, lista);
        sceGuClearColor(0xff402010); sceGuClearDepth(0); sceGuClear(GU_COLOR_BUFFER_BIT | GU_DEPTH_BUFFER_BIT);
        ScePspFVector3 luz = {cosf(n * .02f), 1, sinf(n * .02f)};
        sceGuLight(0, GU_DIRECTIONAL, GU_DIFFUSE_AND_SPECULAR, &luz); sceGuLightColor(0, GU_DIFFUSE, 0xffffffff); sceGuAmbient(0xff404040); sceGuSpecular(12);
        sceGumMatrixMode(GU_PROJECTION); sceGumLoadIdentity(); sceGumPerspective(60, 16 / 9.f, .5f, 200);
        sceGumMatrixMode(GU_VIEW); sceGumLoadIdentity(); { ScePspFVector3 p = {0, 0, -26}; sceGumTranslate(&p); sceGumRotateY(n * .01f); }
        sceGuTexFilter(GU_LINEAR, GU_LINEAR); sceGuTexWrap(GU_REPEAT, GU_REPEAT); sceGuClutMode(GU_PSM_8888, 0, 255, 0);
        sceGumMatrixMode(GU_MODEL);
        for (int i = 0; i < OBJETOS; i++) {
            int t = i % TEXTURAS;
            sceGuClutLoad(32, paleta[t]); sceGuTexMode(GU_PSM_T8, 0, 0, 0); sceGuTexImage(0, 64, 64, 64, tex[t]);
            sceGuTexFunc(i & 1 ? GU_TFX_MODULATE : GU_TFX_ADD, GU_TCC_RGB);
            if (i % 9 == 0) { sceGuEnable(GU_BLEND); sceGuBlendFunc(GU_ADD, GU_SRC_ALPHA, GU_ONE_MINUS_SRC_ALPHA, 0, 0); } else sceGuDisable(GU_BLEND);
            if (i % 14 == 0) { sceGuEnable(GU_ALPHA_TEST); sceGuAlphaFunc(GU_GREATER, 16, 255); } else sceGuDisable(GU_ALPHA_TEST);
            ScePspFVector3 p = {(i % 25 - 12) * 1.7f, (i / 25 - 7) * 1.7f, sinf(i + n * .05f) * 4}, g = {n * .03f + i, i * .7f, 0};
            sceGumLoadIdentity(); sceGumTranslate(&p); sceGumRotateXYZ(&g);
            sceGumDrawArray(GU_TRIANGLES, GU_TEXTURE_32BITF | GU_COLOR_8888 | GU_NORMAL_32BITF | GU_VERTEX_32BITF | GU_INDEX_16BIT | GU_TRANSFORM_3D, 12 * 12 * 6, ibola, bola);
        }
        for (int k = 0; k < 10; k++) {  // personajes con huesos
            ScePspFMatrix4 h;
            for (int b = 0; b < 4; b++) { ScePspFVector3 g = {0, 0, sinf(n * .06f + k) * b * .2f}; gumLoadIdentity(&h); gumRotateXYZ(&h, &g); sceGuBoneMatrix(b, &h); sceGuMorphWeight(b, 1); }
            ScePspFVector3 p = {k * 3 - 13, 0, 9}; sceGumLoadIdentity(); sceGumTranslate(&p);
            sceGumDrawArray(GU_TRIANGLES, GU_WEIGHTS(4) | GU_WEIGHT_32BITF | GU_TEXTURE_32BITF | GU_NORMAL_32BITF | GU_VERTEX_32BITF | GU_INDEX_16BIT | GU_TRANSFORM_3D, 32 * 32 * 6, itubo, tubo);
        }
        // brillo: el cuadro anterior encima, a trozos
        sceGuDisable(GU_LIGHTING); sceGuDisable(GU_DEPTH_TEST); sceGuEnable(GU_BLEND); sceGuBlendFunc(GU_ADD, GU_FIX, GU_FIX, 0x303030, 0xffffff);
        sceGuTexMode(GU_PSM_8888, 0, 0, 0); sceGuTexFunc(GU_TFX_REPLACE, GU_TCC_RGB); sceGuTexImage(0, 512, 256, 512, (char *)0x04000000 + (n & 1 ? 0 : 0x88000));
        for (int x = 0; x < 480; x += 32) {
            struct { short u, v, x, y, z; } *q = sceGuGetMemory(2 * 10);
            q[0].u = x; q[0].v = 0; q[0].x = x; q[0].y = 0; q[0].z = 0; q[1].u = x + 32; q[1].v = 256; q[1].x = x + 32; q[1].y = 272; q[1].z = 0;
            sceGuDrawArray(GU_SPRITES, GU_TEXTURE_16BIT | GU_VERTEX_16BIT | GU_TRANSFORM_2D, 2, 0, q);
        }
        sceGuEnable(GU_LIGHTING); sceGuEnable(GU_DEPTH_TEST);
        sceGuFinish(); sceGuSync(0, 0);
        sceDisplayWaitVblankStart(); atras = sceGuSwapBuffers(); (void)atras;
        cuadros = n;
    }
}
