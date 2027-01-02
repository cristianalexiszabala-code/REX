"""Pone la tabla «## Descargar» en las notas de una versión y nombres claros a los instaladores.
Uso: portada.py v0.51.0 [--final] | portada.py v0.51.0 --probar < notas.md   (--final: solo lo que ya está subido)"""
import json, os, re, subprocess, sys

REPO = os.environ.get("GITHUB_REPOSITORY", "cristianalexiszabala-code/REX")
EQUIPOS = [  # (fila, archivo, enlace, qué hacer, nombre en la lista de archivos)
    ("🪟 **Windows 10 y 11**", "REX_{v}_x64-setup.exe", "Descargar para Windows", "Ábrelo y listo", "REX para Windows 10 y 11 (instalador)"),
    ("🤖 **Android 8 o más** y Android TV", "REX-android.apk", "Descargar para Android", "Instálalo y permite «orígenes desconocidos»", "REX para Android (teléfono y tele)"),
    ("🐧 **Linux**", "REX_{v}_amd64.AppImage", "Descargar para Linux", "Dale permiso de ejecución y ábrelo", "REX para Linux (AppImage)"),
    ("🐧 **Ubuntu, Mint y Debian**", "REX_{v}_amd64.deb", "Descargar .deb", "Ábrelo con el instalador de programas", "REX para Ubuntu, Mint y Debian (.deb)"),
    ("🍎 **Mac** (de prueba)", "REX_{v}_aarch64.dmg", "Descargar para Mac", "Clic derecho › Abrir", "REX para Mac (de prueba)"),
    ("📱 **iPhone y iPad** (de prueba)", "REX-iphone-sinfirma.ipa", "Descargar para iPhone", "Se instala con Sideloadly", "REX para iPhone/iPad (sin firma: instalar con Sideloadly o AltStore)"),
]


def con_tabla(notas, tag, hay=None):
    v = tag.lstrip("v")
    filas = [f"| {e} | [**{t}**](https://github.com/{REPO}/releases/download/{tag}/{a.format(v=v)}) | {q} |"
             for e, a, t, q, _ in EQUIPOS if hay is None or a.format(v=v) in hay]
    tabla = "## Descargar\n\n| Tu equipo | Archivo | Cómo se instala |\n|---|---|---|\n" + "\n".join(filas) + \
        "\n\nLos demás archivos de abajo no hacen falta: REX los baja solo cuando los necesita.\n\n"
    notas = re.sub(r"## Descargar[\s\S]*?(?=\n## |$)", "", notas.replace("\r\n", "\n")).strip()
    intro, _, resto = notas.partition("\n\n")
    if intro.startswith(("#", "-")):
        intro, resto = "", notas
    resto = resto.strip()
    if resto and not resto.startswith("## "):
        resto = "## Novedades\n\n" + resto
    return (intro + "\n\n" if intro else "") + tabla + resto


def gh(*a, **k):
    return subprocess.run(["gh", "api", *a], check=True, capture_output=True, text=True, **k).stdout


if __name__ == "__main__":
    tag = sys.argv[1]
    if "--probar" in sys.argv:
        sys.stdout.write(con_tabla(sys.stdin.read(), tag))
        sys.exit()
    rel = json.loads(gh(f"repos/{REPO}/releases/tags/{tag}"))
    hay = {a["name"] for a in rel["assets"]} if "--final" in sys.argv else None
    if hay is not None:
        hay |= {"REX-android.apk"}  # lo sube otro flujo y puede tardar más
    gh("-X", "PATCH", f"repos/{REPO}/releases/{rel['id']}", "--input", "-", input=json.dumps({"body": con_tabla(rel["body"] or "", tag, hay)}))
    nombres = {a.format(v=tag.lstrip("v")): n for _, a, _, _, n in EQUIPOS}
    for a in rel["assets"]:
        if a["name"] in nombres and a["label"] != nombres[a["name"]]:
            gh("-X", "PATCH", f"repos/{REPO}/releases/assets/{a['id']}", "-f", f"label={nombres[a['name']]}")
