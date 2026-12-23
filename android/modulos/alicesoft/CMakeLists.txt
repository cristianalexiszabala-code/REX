# xsystem4 para el navegador (Emscripten), sin tocar el sistema de compilación original. Autor: CAZU
cmake_minimum_required(VERSION 3.16)
project(rex_alicesoft C)
set(MOTOR "" CACHE PATH "código de xsystem4 con parches.py aplicado")
set(DEPS "" CACHE PATH "carpeta con libjpeg-turbo, libwebp (compilados en jt/ y wp/) y cglm")
find_package(FLEX REQUIRED)
find_package(BISON REQUIRED)
set(S4 ${MOTOR}/subprojects/libsys4)
set(G ${CMAKE_BINARY_DIR}/gen)
file(MAKE_DIRECTORY ${G})
file(WRITE ${G}/version.h "#define XSYSTEM4_VERSION \"REX\"\n")
add_custom_command(OUTPUT ${G}/ini_lexer.yy.c COMMAND ${FLEX_EXECUTABLE} -o ${G}/ini_lexer.yy.c ${S4}/src/ini_lexer.l DEPENDS ${S4}/src/ini_lexer.l)
add_custom_command(OUTPUT ${G}/ini_parser.tab.c ${G}/ini_parser.tab.h
  COMMAND ${BISON_EXECUTABLE} ${S4}/src/ini_parser.y --defines=${G}/ini_parser.tab.h --output=${G}/ini_parser.tab.c DEPENDS ${S4}/src/ini_parser.y)
file(GLOB_RECURSE FUENTES ${MOTOR}/src/*.c ${S4}/src/*.c)
# Fuera: películas por ffmpeg (se usa plmpeg) y el depurador.
list(FILTER FUENTES EXCLUDE REGEX "movie_ffmpeg|/src/debug|debugger_scm")
add_executable(xsystem4 ${FUENTES} ${G}/ini_lexer.yy.c ${G}/ini_parser.tab.c ${G}/ini_parser.tab.h apoyo/ffi_wasm.c apoyo/sonido.c)
target_include_directories(xsystem4 PRIVATE apoyo ${G} ${MOTOR}/include ${S4}/include ${S4}/src
  ${DEPS}/cglm/include ${DEPS}/libwebp/src ${DEPS}/libjpeg-turbo ${DEPS}/jt)
target_compile_definitions(xsystem4 PRIVATE _DEFAULT_SOURCE RELEASE USE_GLES XSYS4_DATA_DIR="/rex")
set(PUERTOS -sUSE_SDL=2 -sUSE_FREETYPE=1 -sUSE_LIBPNG=1 -sUSE_ZLIB=1 -sUSE_VORBIS=1 -sUSE_OGG=1)
target_compile_options(xsystem4 PRIVATE -std=gnu11 -O2 -w ${PUERTOS})
target_link_libraries(xsystem4 PRIVATE ${DEPS}/jt/libturbojpeg.a ${DEPS}/wp/libwebp.a ${DEPS}/wp/libsharpyuv.a)
target_link_options(xsystem4 PRIVATE -O2 ${PUERTOS} -sMIN_WEBGL_VERSION=2 -sMAX_WEBGL_VERSION=2 -sFULL_ES3=1
  -sASYNCIFY=1 -sASYNCIFY_STACK_SIZE=1048576 -sEMULATE_FUNCTION_POINTER_CASTS=1
  -sBINARYEN_EXTRA_PASSES=--pass-arg=max-func-params@40
  -sALLOW_MEMORY_GROWTH=1 -sINITIAL_MEMORY=134217728 -sTOTAL_STACK=4194304 -sFORCE_FILESYSTEM=1
  -sEXIT_RUNTIME=0 -sINVOKE_RUN=0 "-sEXPORTED_RUNTIME_METHODS=['FS','callMain']" -sENVIRONMENT=web
  -sMODULARIZE=1 -sEXPORT_NAME=motorAlice
  "SHELL:--preload-file ${MOTOR}/shaders@/rex/shaders" "SHELL:--preload-file ${MOTOR}/fonts/VL-Gothic-Regular.ttf@/rex/fonts/VL-Gothic-Regular.ttf")
