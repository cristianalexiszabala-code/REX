#!/usr/bin/env python3
"""Cambios de REX a xsystem4 para el navegador. Uso: parches.py <carpeta del motor>. Autor: CAZU"""
import re, sys
from pathlib import Path

raiz = Path(sys.argv[1])

def cambiar(archivo, viejo, nuevo, veces=1):
    p = raiz / archivo
    t = p.read_text(encoding="utf-8")
    if nuevo in t:
        return
    if t.count(viejo) != veces:
        sys.exit(f"{archivo}: no encuentro el texto esperado: {viejo[:60]!r}")
    p.write_text(t.replace(viejo, nuevo), encoding="utf-8")

# Una vuelta de pantalla deja respirar al navegador (sin esto los bucles del juego lo congelan).
cambiar("src/video.c", "	SDL_GL_SwapWindow(sdl.window);", """	SDL_GL_SwapWindow(sdl.window);
#ifdef __EMSCRIPTEN__
	emscripten_sleep(0);
#endif""")
cambiar("src/video.c", "#include <SDL.h>\n", "#include <SDL.h>\n#ifdef __EMSCRIPTEN__\n#include <emscripten.h>\n#endif\n")

# Ventanas del sistema: Aceptar/Cancelar pregunta en la página, los avisos de error del juego van al
# informe (en el PC se podía «continuar») y un fallo del motor se dice en la pantalla de REX.
cambiar("src/vm.c", """		if (SDL_ShowMessageBox(&mbox, &result)) {
			WARNING("Error displaying message box");
		}
		free(utf);
		if (result == 1) {
			// stop execution""", """#ifndef __EMSCRIPTEN__
		if (SDL_ShowMessageBox(&mbox, &result)) {
			WARNING("Error displaying message box");
		}
#endif
		free(utf);
		if (result == 1) {
			// stop execution""")
cambiar("src/vm.c", """		if (SDL_ShowMessageBox(&mbox, &result)) {
			WARNING("Error displaying message box");
		}
		free(utf);
		heap_unref""", """		if (REX_PREGUNTAR) {
			WARNING("Error displaying message box");
		}
		free(utf);
		heap_unref""")
cambiar("src/vm.c", "#include <SDL.h> // for system.MsgBox\n", """#include <SDL.h> // for system.MsgBox
#ifdef __EMSCRIPTEN__
#include <emscripten.h>
#define REX_PREGUNTAR (result = EM_ASM_INT({ return REXPreguntar(UTF8ToString($0)) ? 1 : 0; }, utf), 0)
#else
#define REX_PREGUNTAR SDL_ShowMessageBox(&mbox, &result)
#endif
""")
cambiar("src/system4.c", "	SDL_ShowSimpleMessageBox(SDL_MESSAGEBOX_ERROR, \"xsystem4\", msg, NULL);", """#ifdef __EMSCRIPTEN__
	EM_ASM({ REXFallo(UTF8ToString($0)); }, msg);
#else
	SDL_ShowSimpleMessageBox(SDL_MESSAGEBOX_ERROR, "xsystem4", msg, NULL);
#endif""")
cambiar("src/system4.c", "#include <stdlib.h>\n", "#include <stdlib.h>\n#ifdef __EMSCRIPTEN__\n#include <emscripten.h>\n#endif\n")

# Nítido en pantallas de celular: se dibuja a los puntos reales y el toque se pasa a esa medida.
cambiar("src/video.c", "SDL_WINDOW_OPENGL | SDL_WINDOW_SHOWN | SDL_WINDOW_RESIZABLE", "SDL_WINDOW_OPENGL | SDL_WINDOW_SHOWN | SDL_WINDOW_RESIZABLE | SDL_WINDOW_ALLOW_HIGHDPI")
cambiar("src/input.c", "	SDL_GetMouseState(&wx, &wy);\n", """	SDL_GetMouseState(&wx, &wy);
	rex_a_puntos(&wx, &wy);
""")
cambiar("src/input.c", "		if (SDL_PointInRect(&p, &sdl.viewport))", """		rex_a_puntos(&p.x, &p.y);
		if (SDL_PointInRect(&p, &sdl.viewport))""")
cambiar("src/input.c", "bool mouse_focus = true;\n", """static void rex_a_puntos(int *x, int *y)
{
	int w, h, pw, ph;
	SDL_GetWindowSize(sdl.window, &w, &h);
	SDL_GL_GetDrawableSize(sdl.window, &pw, &ph);
	if (w > 0 && h > 0) {
		*x = *x * pw / w;
		*y = *y * ph / h;
	}
}

bool mouse_focus = true;
""")

# Sin programas de Linux (captura con zenity); la fuente se lee entera, como en Android.
for a in ("src/screenshot.c", "src/font_freetype.c"):
    p = raiz / a
    t = p.read_text(encoding="utf-8")
    p.write_text(re.sub(r"#ifdef __ANDROID__", "#if defined(__ANDROID__) || defined(__EMSCRIPTEN__)", t), encoding="utf-8")
