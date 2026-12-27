#!/usr/bin/env python3
"""Pasa los programas de la gráfica (los de grafica.rs y medias.rs, escritos para OpenGL) a Vulkan.

Uso: python3 armar.py   (necesita glslangValidator). Deja los .spv aquí; se guardan en el repo para no pedirle
esa herramienta a quien compile REX. Hay que correrlo si cambia alguno de esos textos. Firmado: CAZU
"""
import hashlib, pathlib, re, subprocess, tempfile

AQUI = pathlib.Path(__file__).resolve().parent
RUST = "".join((AQUI.parent / "src" / f).read_text() for f in ("grafica.rs", "medias.rs"))
LUGAR = {"t": 0, "p": 0, "c": 1, "g": 2, "k": 3, "l": 4}
COPIA = "uniform highp sampler2D t; uniform vec4 u; uniform vec2 v; out vec4 sale;\nvoid main() { sale = vec4(textureLod(t, gl_FragCoord.xy * u.xy / vec2(textureSize(t, 0)), 0.).rgb, 1.); }"

def texto(nombre):
    return re.search(r'const %s: &str = "(.*?)";' % nombre, RUST, re.S).group(1)

def pasar(cuerpo, vertice):
    cuerpo = cuerpo.replace("gl_VertexID", "gl_VertexIndex")
    cuerpo = re.sub(r"precision highp \w+;", "", cuerpo)
    cuerpo = re.sub(r"uniform vec[24] [uv];|uniform highp float m;", "", cuerpo)
    def sueltas(m):
        return "".join(f"layout(set=0, binding={LUGAR[n.strip()]}) uniform {m[1]} {n.strip()};" for n in m[2].split(","))
    cuerpo = re.sub(r"uniform (highp i?sampler2D) ([^;]+);", sueltas, cuerpo)
    cuerpo = re.sub(r"\bout (i?vec4 sale);", r"layout(location=0) out \1;", cuerpo)
    cuerpo = re.sub(r"\bflat (in|out) float corte;", r"layout(location=0) flat \1 float corte;", cuerpo)
    return "#version 450\nprecision highp float; precision highp int;\nlayout(push_constant) uniform Datos { vec4 u; vec2 v; float m; };\n" + cuerpo

todo = {"vertice.vert": texto("VERTICE"), "copia.frag": COPIA, "bordes.frag": texto("BORDES"), "punto.frag": texto("PUNTO"), "escala.frag": texto("ESCALA"), "gris.frag": texto("GRIS"), "busca.frag": texto("BUSCA"),
        "centro.frag": texto("CENTRO"), "mezcla.vert": texto("VERTICE_MEZCLA"), "mezcla.frag": texto("MEZCLA")}
for nombre, cuerpo in todo.items():
    with tempfile.TemporaryDirectory() as d:
        f = pathlib.Path(d) / nombre
        f.write_text(pasar(cuerpo, nombre.endswith("vert")))
        subprocess.run(["glslangValidator", "-V", "--target-env", "vulkan1.0", "-Os", "-g0", str(f), "-o", str(AQUI / (nombre + ".spv"))], check=True)
