# Busca un texto en la página de REX (WebView de la app de prueba) y dice dónde tocar, en píxeles. Vacío si no está a la vista.
# uiautomator no sirve ahí: con la página animada nunca da la pantalla por quieta. Firmado: CAZU
import json, subprocess, sys, urllib.request
import websocket
JS = """(t => {
  if (document.visibilityState !== 'visible') return t ? '' : 'oculta';
  if (!t) return document.body.innerText.slice(0, 1500);
  const v = [...document.querySelectorAll('body *')].filter(e => e.textContent.includes(t) && e.getClientRects().length && ![...e.children].some(h => h.textContent.includes(t) && h.getClientRects().length));
  const e = v.pop(); if (!e) return '';
  e.scrollIntoView({ block: 'center' });
  const r = e.getBoundingClientRect(), d = devicePixelRatio, x = r.left + r.width / 2, y = r.top + r.height / 2, en = document.elementFromPoint(x, y);
  return en && (en.contains(e) || e.contains(en)) ? Math.round(x * d) + ' ' + Math.round(y * d) : '';
})(%s)"""
def adb(*a): return subprocess.run(["adb", *a], capture_output=True, text=True).stdout.strip()
try:
    pid = adb("shell", "pidof", "com.cazu.rex.movil").split()[0]
    adb("forward", "tcp:9333", "localabstract:webview_devtools_remote_" + pid)
    hojas = json.load(urllib.request.urlopen("http://127.0.0.1:9333/json", timeout=10))
    u = [h for h in hojas if h["type"] == "page"][0]["webSocketDebuggerUrl"]
    w = websocket.create_connection(u, timeout=10, suppress_origin=True)
    w.send(json.dumps({"id": 1, "method": "Runtime.evaluate", "params": {"expression": JS % json.dumps(sys.argv[1] if len(sys.argv) > 1 else "")}}))
    print(json.loads(w.recv())["result"]["result"].get("value", ""))
except Exception as e:
    print("web:", repr(e), file=sys.stderr)
