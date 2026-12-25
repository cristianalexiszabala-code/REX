// Prueba de jugar con amigos: dos PSP se juntan por ad hoc, se mandan un número cada cuadro y cuentan los del otro.
// Verde = llegan mensajes. Firmado: CAZU
#include <pspkernel.h>
#include <pspdebug.h>
#include <pspdisplay.h>
#include <pspnet.h>
#include <pspnet_adhoc.h>
#include <pspnet_adhocctl.h>
#include <psputility.h>
#include <pspwlan.h>
#include <string.h>
PSP_MODULE_INFO("REX amigos", 0, 1, 0);
PSP_MAIN_THREAD_ATTR(THREAD_ATTR_USER);
#define P pspDebugScreenPrintf
int main(void) {
    pspDebugScreenInit();
    sceUtilityLoadNetModule(PSP_NET_MODULE_COMMON);
    sceUtilityLoadNetModule(PSP_NET_MODULE_ADHOC);
    struct productStruct juego = { 0, "REXA00001" };
    int a = sceNetInit(0x20000, 0x20, 0x1000, 0x20, 0x1000), b = sceNetAdhocInit(), c = sceNetAdhocctlInit(0x2000, 0x30, &juego);
    int d = sceNetAdhocctlConnect("REX"), estado = 0;
    for (int i = 0; i < 1200 && estado != 1; i++) { sceNetAdhocctlGetState(&estado); sceDisplayWaitVblankStart(); }
    unsigned char yo[8] = { 0 }, todos[6] = { 255, 255, 255, 255, 255, 255 }, de[6];
    sceWlanGetEtherAddr(yo);
    int s = sceNetAdhocPdpCreate(yo, 0x309, 0x2000, 0);
    unsigned mando = 0, llegan = 0, ultimo = 0;
    for (;;) {
        mando++;
        sceNetAdhocPdpSend(s, todos, 0x309, &mando, 4, 0, 1);
        for (;;) {
            unsigned n; int largo = 4; unsigned short puerto;
            if (sceNetAdhocPdpRecv(s, de, &puerto, &n, &largo, 0, 1) < 0) break;
            llegan++; ultimo = n;
        }
        pspDebugScreenSetBackColor(llegan ? 0xFF207020 : 0xFF202070);
        if (mando % 60 == 1) pspDebugScreenClear();
        pspDebugScreenSetXY(0, 2);
        P(" inicio %x %x %x %x  estado %d  pdp %x\n\n mando %u\n llegan %u\n ultimo %u\n", a, b, c, d, estado, s, mando, llegan, ultimo);
        sceDisplayWaitVblankStart();
    }
}
