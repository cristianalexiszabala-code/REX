#!/usr/bin/env python3
"""Cambios de REX al motor Kirikiri SDL2 (MIT) antes de compilarlo para el navegador.

  python3 -I parches.py <carpeta de krkrsdl2>

- «/rex/antes.tjs» corre antes que startup.tjs: el juego queda sin tocar.
- «/rex/tras/<guion>» corre después de cada guion del juego con ese nombre (en minúsculas).
- Textos sin marca: UTF-8 y, si no lo es, Shift-JIS o GBK (los juegos de Kirikiri 2).
- System.exePath es la carpeta del juego: ahí se buscan patch.xp3 (y la traducción de REX) y savedata.
- Sonido .ogg (rex_vorbis.cpp).
- showModal avisa en vez de quedarse esperando para siempre (en el navegador no se puede esperar).
Firmado: CAZU
"""
import shutil
import sys
from pathlib import Path

raiz = Path(sys.argv[1])


def cambiar(rel, *pares):
    p = raiz / rel
    t = p.read_bytes().decode("utf-8")
    crlf = "\r\n" in t
    t = t.replace("\r\n", "\n")
    for viejo, nuevo in pares:
        if t.count(viejo) != 1:
            sys.exit(f"{rel}: no encuentro (o está repetido) lo que hay que cambiar:\n{viejo}")
        t = t.replace(viejo, nuevo)
    p.write_bytes((t.replace("\n", "\r\n") if crlf else t).encode("utf-8"))


cambiar(
    "external/krkrz/base/ScriptMgnIntf.cpp",
    (
        "void TVPExecuteStorage(const ttstr &name, iTJSDispatch2 *context, tTJSVariant *result, bool isexpression,\n\tconst tjs_char * modestr)\n{\n",
        """static void REXTrasGuion(const ttstr &guion)
{
	static bool dentro = false;
	if(dentro) return;
	ttstr baja(guion);
	baja.ToLowerCase();
	ttstr extra = ttstr(TJS_W("file://./rex/tras/")) + baja;
	if(!TVPIsExistentStorage(extra)) return;
	dentro = true;
	try { TVPExecuteStorage(extra); } catch(...) { dentro = false; throw; }
	dentro = false;
}
//---------------------------------------------------------------------------
void TVPExecuteStorage(const ttstr &name, iTJSDispatch2 *context, tTJSVariant *result, bool isexpression,
	const tjs_char * modestr)
{
""",
    ),
    ("\t\t\tif( isbytecode ) return;\n\t\t}\n\t}\n\n\tttstr place(TVPSearchPlacedPath(name));\n\tttstr shortname(TVPExtractStorageName(place));\n\n\tiTJSTextReadStream * stream = TVPCreateTextStreamForReadByEncoding(place, modestr,TVPScriptTextEncoding);",
     "\t\t\tif( isbytecode ) { if(!isexpression) REXTrasGuion(shortname); return; }\n\t\t}\n\t}\n\n\tttstr place(TVPSearchPlacedPath(name));\n\tttstr shortname(TVPExtractStorageName(place));\n\n\tiTJSTextReadStream * stream = TVPCreateTextStreamForReadByEncoding(place, modestr,TVPScriptTextEncoding);"),
    ("\t\t\tTVPScriptEngine->ExecScript(buffer, result, context,\n\t\t\t\t&shortname);\n\t\telse\n\t\t\tTVPScriptEngine->EvalExpression(buffer, result, context,\n\t\t\t\t&shortname);\n\t}\n}\n//---------------------------------------------------------------------------\nvoid TVPCompileStorage",
     "\t\t{\n\t\t\tTVPScriptEngine->ExecScript(buffer, result, context,\n\t\t\t\t&shortname);\n\t\t\tREXTrasGuion(shortname);\n\t\t}\n\t\telse\n\t\t\tTVPScriptEngine->EvalExpression(buffer, result, context,\n\t\t\t\t&shortname);\n\t}\n}\n//---------------------------------------------------------------------------\nvoid TVPCompileStorage"),
    ("\t\t\tTVPAddLog( TVPInfoLoadingStartupScript + TVPStartupScriptName );\n",
     "\t\t\tif(TVPIsExistentStorage(TJS_W(\"file://./rex/antes.tjs\"))) TVPExecuteStorage(TJS_W(\"file://./rex/antes.tjs\"));\n\t\t\tTVPAddLog( TVPInfoLoadingStartupScript + TVPStartupScriptName );\n"),
)
cambiar(
    "src/core/sdl2/SDLApplication.cpp",
    ("void TVPWindowWindow::ShowWindowAsModal()\n{\n#if defined(KRKRSDL2_WINDOW_SIZE_IS_LAYER_SIZE)",
     "void TVPWindowWindow::ShowWindowAsModal()\n{\n#if defined(KRKRSDL2_WINDOW_SIZE_IS_LAYER_SIZE) || defined(__EMSCRIPTEN__)"),
)
cambiar(
    "external/krkrz/base/TextStream.cpp",
    ("//---------------------------------------------------------------------------\n// Interface to tTJSTextStream\n",
     """#ifdef __EMSCRIPTEN__
#include <emscripten.h>
// Shift-JIS o GBK con el conversor del navegador. Devuelve las letras escritas (nunca más que bytes hay).
EM_JS(int, REXTextoViejo, (const char *de, int n, void *a), {
	var b = HEAPU8.slice(de, de + n), t = "";
	try { t = new TextDecoder("shift_jis", { fatal: true }).decode(b); }
	catch (e) { try { t = new TextDecoder("gbk", { fatal: true }).decode(b); } catch (e2) { t = new TextDecoder("shift_jis").decode(b); } }
	var i = 0;
	for (; i < t.length && i < n; i++) HEAPU16[(a >> 1) + i] = t.charCodeAt(i);
	return i;
});
#endif
//---------------------------------------------------------------------------
// Interface to tTJSTextStream
"""),
    ("""							BufferLen = TVPUtf8ToWideCharString((const char*)nbuf, NULL);
							if(BufferLen == (size_t)-1) TVPThrowExceptionMessage(TJSNarrowToWideConversionError);
							Buffer = new tjs_char [ BufferLen +1];
							TVPUtf8ToWideCharString((const char*)nbuf, Buffer);
						} else""",
     """							BufferLen = TVPUtf8ToWideCharString((const char*)nbuf, NULL);
#ifdef __EMSCRIPTEN__
							if(BufferLen == (size_t)-1) {
								Buffer = new tjs_char [ size +1];
								BufferLen = REXTextoViejo((const char*)nbuf, (int)size, Buffer);
							} else
#endif
							{
							if(BufferLen == (size_t)-1) TVPThrowExceptionMessage(TJSNarrowToWideConversionError);
							Buffer = new tjs_char [ BufferLen +1];
							TVPUtf8ToWideCharString((const char*)nbuf, Buffer);
							}
						} else"""),
)
# kremscripten.cpp dentro de una biblioteca .a se pierde al enlazar: va directo en el programa.
cambiar("CMakeLists.txt",
        ("list(APPEND KRKRSDL2COMMON_SRC src/plugins/kremscripten.cpp)", "list(APPEND KRKRSDL2_SRC src/plugins/kremscripten.cpp)"),
        ("=['FS','IDBFS']", "=['FS','IDBFS','callMain']"),
        ("list(APPEND KRKRSDL2COMMON_SRC src/support/roundevenf.c)", "list(APPEND KRKRSDL2COMMON_SRC src/support/roundevenf.c src/support/rex_vorbis.cpp)"),
        ("\t-sUSE_SDL=2\n\t-lidbfs.js", "\t-sUSE_SDL=2\n\t-sUSE_VORBIS=1\n\t-lidbfs.js"),
        ("\t-sUSE_SDL=2\n\t-fPIC", "\t-sUSE_SDL=2\n\t-sUSE_VORBIS=1\n\t-fPIC"))
shutil.copy(Path(__file__).with_name("rex_vorbis.cpp"), raiz / "src/support/rex_vorbis.cpp")
cambiar(
    "external/krkrz/sound/WaveIntf.cpp",
    ("extern void TVPRegisterOpusDecoderCreator();", "extern void TVPRegisterOpusDecoderCreator();\nextern void REXRegistrarVorbis();"),
    ("\t\tTVPRegisterOpusDecoderCreator();", "\t\tTVPRegisterOpusDecoderCreator();\n\t\tREXRegistrarVorbis();"),
)
cambiar(
    "src/core/environ/sdl2/Application.cpp",
    ('tjs_string ExePath() {\n\tstatic tjs_string exepath(TJS_W(""));\n', 'tjs_string ExePath() {\n#ifdef __EMSCRIPTEN__\n\tstatic tjs_string exepath(TJS_W("/juego/juego.exe"));\n#else\n\tstatic tjs_string exepath(TJS_W(""));\n#endif\n'),
)
